//! `spectra-mail serve`: one service per session on the socket. It keeps
//! the cache (`mail.db`), runs one worker per account (`worker`: sync,
//! push, the outbox) and answers its clients (`client`, `commands`).

mod accounts;
mod boxes;
mod categories;
mod client;
mod commands;
mod compose;
mod convert;
mod files;
mod labels;
mod mail;
mod moves;
mod notify;
mod outbox;
mod people;
mod pick;
pub mod prefs;
mod recipients;
mod signin;
mod spelling;
mod state;
mod steps;
mod worker;

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use spectra_mail_core::Config;
use spectra_mail_core::config;
use spectra_mail_core::paths::{self, env};
use spectra_mail_core::protocol::{ServerMsg, State, VERSION};
use spectra_rt::sync::{broadcast, mpsc, watch};
use spectra_secret::SecretStore;

use crate::adapters::sqlite::SqliteStore;
use crate::content::adapt::Theme;
use crate::ports::chooser::Chooser;
use crate::ports::directory::Directory;
use crate::ports::discover::Lookup;
use crate::ports::notify::{Action, Notifier};
use crate::ports::pictures::Pictures;
pub use accounts::Live;
use prefs::Prefs;

pub struct Opts {
    pub socket: PathBuf,
    /// `mail.db`, `prefs.json`, `accounts.json`; `None`: in memory only.
    pub state_dir: Option<PathBuf>,
    /// Opened attachments (`$XDG_CACHE_HOME/spectra/mail`); `None`: none kept.
    pub cache_dir: Option<PathBuf>,
    /// A fixed config (tests); `None`: read as the user set it, on each use.
    pub config: Option<Config>,
    pub secrets: Arc<dyn SecretStore>,
    pub lookup: Arc<dyn Lookup>,
    /// An allowed mail's remote pictures (tests: a fake).
    pub pictures: Arc<dyn Pictures>,
    /// The address book (the Contacts app; tests: a fake).
    pub directory: Arc<dyn Directory>,
    /// None: the desktop's notification server.
    pub notifier: Option<Arc<dyn Notifier>>,
    /// None: the desktop portal's file chooser on the session bus.
    pub chooser: Option<Arc<dyn Chooser>>,
    /// Opens the window (a notification's Open); None: `spectra-mail app open`.
    pub opener: Option<Arc<dyn Fn() + Send + Sync>>,
    /// How long a move waits for an undo before it is sent; None: `HOLD`.
    pub hold: Option<Duration>,
    /// How long a refused login is taken for a server still starting
    /// (Bridge before it loaded its users); None: `SETTLE`.
    pub settle: Option<Duration>,
    /// Where the spellcheck dictionaries are, in order (`spectra_spell::search_path`).
    pub dicts: Vec<PathBuf>,
}

impl Opts {
    pub fn session(socket: PathBuf) -> Opts {
        Opts {
            socket,
            state_dir: paths::state_dir(&env),
            cache_dir: std::env::var_os("XDG_CACHE_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
                .map(|c| c.join("spectra/mail")),
            config: None,
            secrets: Arc::new(spectra_secret::Keyring::session("Spectra Mail")),
            lookup: Arc::new(crate::adapters::discover::lookup::NetLookup),
            pictures: Arc::new(crate::adapters::pictures::NetPictures),
            directory: Arc::new(crate::adapters::contacts::ContactsSocket::session()),
            notifier: None,
            chooser: None,
            opener: None,
            hold: None,
            settle: None,
            dicts: spectra_spell::search_path("SPECTRA_MAIL_DICTS"),
        }
    }
}

#[derive(Clone, Debug)]
pub enum Event {
    /// Mail changed in these accounts.
    Changed(Vec<String>),
    /// The window is to show this (`app` clients).
    /// A `show` for the windows (kept for one that says hello later).
    Show(Box<ServerMsg>),
    Bye,
}

pub struct Hub {
    pub store: Mutex<SqliteStore>,
    pub state: watch::Sender<State>,
    pub events: broadcast::Sender<Event>,
    pub accounts: Mutex<Vec<Arc<Live>>>,
    pub prefs: Mutex<Prefs>,
    pub secrets: Arc<dyn SecretStore>,
    pub lookup: Arc<dyn Lookup>,
    pub pictures: Arc<dyn Pictures>,
    pub directory: Arc<dyn Directory>,
    pub notifier: Arc<dyn Notifier>,
    pub chooser: Arc<dyn Chooser>,
    pub opener: Arc<dyn Fn() + Send + Sync>,
    pub hold: Duration,
    pub settle: Duration,
    /// The last move, while it can be undone.
    pub last_move: Mutex<Option<moves::Held>>,
    pub actions: mpsc::UnboundedSender<Action>,
    pub sharing: AtomicBool,
    /// Where opened attachments go.
    pub cache_dir: Option<PathBuf>,
    pub theme: Mutex<Theme>,
    pub hello: ServerMsg,
    pub stop: spectra_rt::sync::Notify,
    /// What `show` asked last (the window reads it on `hello`).
    pub window: Mutex<Option<ServerMsg>>,
    /// Sign-ins in steps waiting for an answer, by account name (M12).
    pub signing: Mutex<std::collections::HashMap<String, steps::Pending>>,
    pub accounts_file: Option<PathBuf>,
    /// The compose window's spellchecker; its dictionaries load on first use.
    pub spell: spectra_spell::Checker,
    /// The languages with a dictionary, found at the start.
    /// Who senders are, as Contacts answered (M19).
    pub people: Mutex<people::Cache>,
    /// Windows connected (the held Contacts connection only while one is).
    pub windows: std::sync::atomic::AtomicUsize,
    /// Contacts answers the contact card.
    pub contacts_card: AtomicBool,
    pub languages: Vec<String>,
    config: Option<Config>,
}

/// A move waits this long for an undo (the window's snackbar shows as long).
pub const HOLD: Duration = Duration::from_secs(6);

/// Bridge refuses every login until its users are loaded (about a second
/// after its port opens; longer on a slow start): tried again this long.
pub const SETTLE: Duration = Duration::from_secs(120);

impl Hub {
    /// The config now: a change applies to the next use.
    pub fn config(&self) -> Config {
        if let Some(c) = &self.config {
            return c.clone();
        }
        config::load(&config::source(&env)).unwrap_or_else(|e| {
            eprintln!("mail: {e:#}; the defaults instead");
            Config::default()
        })
    }

    pub fn live(&self, name: &str) -> Option<Arc<Live>> {
        self.accounts
            .lock()
            .unwrap()
            .iter()
            .find(|l| l.name == name)
            .cloned()
    }

    pub fn changed(&self, accounts: Vec<String>) {
        self.recount();
        let _ = self.events.send(Event::Changed(accounts));
    }
}

pub async fn serve(o: Opts) -> anyhow::Result<()> {
    let Some(bound) = spectra_servicekit::socket::claim(&o.socket, Duration::from_secs(2)).await?
    else {
        eprintln!("mail: one is already running ({})", o.socket.display());
        return Ok(());
    };
    let store = match &o.state_dir {
        Some(d) => SqliteStore::open(&d.join("mail.db"))?,
        None => SqliteStore::memory(),
    };
    let me = spectra_mail_core::launch::Build::running();
    let (state, _) = watch::channel(State::default());
    let (events, _) = broadcast::channel(256);
    let (actions, action_rx) = mpsc::unbounded_channel();
    let notifier: Arc<dyn Notifier> = o
        .notifier
        .unwrap_or_else(|| Arc::new(crate::adapters::notify::Desktop));
    let hub = Arc::new(Hub {
        store: Mutex::new(store),
        state,
        events,
        accounts: Mutex::new(Vec::new()),
        prefs: Mutex::new(Prefs::load(
            o.state_dir.as_ref().map(|d| d.join("prefs.json")),
        )),
        secrets: o.secrets,
        lookup: o.lookup,
        pictures: o.pictures,
        directory: o.directory,
        notifier,
        chooser: o
            .chooser
            .unwrap_or_else(|| Arc::new(crate::adapters::portal::Portal::default())),
        opener: o
            .opener
            .unwrap_or_else(|| Arc::new(crate::cli::app::open_window)),
        hold: o.hold.unwrap_or(HOLD),
        settle: o.settle.unwrap_or(SETTLE),
        last_move: Mutex::new(None),
        actions,
        sharing: AtomicBool::new(false),
        cache_dir: o.cache_dir.clone(),
        theme: Mutex::new(Theme::new("#24273a", "#cad3f5")),
        hello: ServerMsg::Hello {
            version: VERSION,
            pid: std::process::id(),
            build: me.id,
            exe: me.exe,
        },
        stop: spectra_rt::sync::Notify::new(),
        signing: Mutex::new(Default::default()),
        window: Mutex::new(None),
        accounts_file: o
            .state_dir
            .as_ref()
            .map(|d| d.join(spectra_accounts::store::FILE)),
        spell: spectra_spell::Checker::new(
            o.dicts.clone(),
            o.state_dir.as_ref().map(|d| d.join("words.txt")),
        ),
        languages: spectra_spell::Dictionaries::new(o.dicts).languages(),
        people: Mutex::new(people::Cache::new(people::MAX)),
        windows: Default::default(),
        contacts_card: AtomicBool::new(false),
        config: o.config,
    });
    eprintln!(
        "mail: service {} on {}",
        std::process::id(),
        o.socket.display()
    );
    accounts::reload(&hub);
    let acting = spectra_rt::spawn(notify::actions(hub.clone(), action_rx));
    let listening = spectra_rt::spawn(people::listen(hub.clone()));
    let (listener, release) = bound.into_parts();
    let server = spectra_rt::spawn(client::accept(listener, hub.clone()));
    let shutdown = spectra_servicekit::signal::shutdown()?;
    spectra_rt::future::or(shutdown, hub.stop.notified()).await;
    let _ = hub.events.send(Event::Bye);
    spectra_rt::time::sleep(Duration::from_millis(100)).await;
    release.release();
    server.abort();
    acting.abort();
    listening.abort();
    for l in hub.accounts.lock().unwrap().drain(..) {
        l.stop();
    }
    crate::adapters::proton::bridge::RUNNER.stop();
    eprintln!("mail: stopped");
    Ok(())
}

#[cfg(test)]
mod tests;

impl Hub {
    /// Tells every window what to show, and keeps it for one that starts.
    pub fn show(&self, show: ServerMsg) {
        *self.window.lock().unwrap() = Some(show.clone());
        let _ = self.events.send(Event::Show(Box::new(show)));
    }
}
