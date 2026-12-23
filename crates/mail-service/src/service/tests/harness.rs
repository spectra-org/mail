//! The service in this process on a temp socket and state dir, two fake
//! servers (an IMAP account and a fake Bridge), a FakeStore keyring, a
//! notifier that records, and an autodetect that never leaves the test.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use spectra_mail_core::Config;
use spectra_mail_core::config::{AccountConfig, Security, Server};
use spectra_mail_core::protocol::{ClientMsg, Role, ServerMsg, State, VERSION};
use spectra_mail_core::recipients::{Completion, Expanded};
use spectra_mail_fake::{Fake, Security as FS, listen, seed};
use spectra_rt::BoxFuture;
use spectra_secret::FakeStore;
use spectra_servicekit::link::Link;

use crate::ports::chooser::{Ask, Chooser, Chosen};
use crate::ports::directory::Directory;
use crate::ports::discover::Lookup;
use crate::ports::notify::{Action, NewMail, Notifier};
use crate::service::{Opts, serve};

pub const WAIT: Duration = Duration::from_secs(10);
/// The undo window in tests.
pub const HOLD: Duration = Duration::from_millis(1500);
/// How long a refused login may be Bridge still starting, in tests.
pub const SETTLE: Duration = Duration::from_secs(3);

/// The notifications shown; with `click` on, each is clicked (Open).
#[derive(Default)]
pub struct Recorded {
    pub shown: Mutex<Vec<NewMail>>,
    pub click: std::sync::atomic::AtomicBool,
}

impl Recorded {
    pub fn all(&self) -> Vec<NewMail> {
        self.shown.lock().unwrap().clone()
    }
}

impl Notifier for Recorded {
    fn notify<'a>(&'a self, n: &'a NewMail) -> BoxFuture<'a, Option<Action>> {
        Box::pin(async move {
            self.shown.lock().unwrap().push(n.clone());
            self.click
                .load(std::sync::atomic::Ordering::Relaxed)
                .then(|| Action::Open(n.id.clone()))
        })
    }
}

/// The Contacts app with one group: Family, Ana and Maya with an
/// address, Oma without.
pub struct FakeContacts;

impl Directory for FakeContacts {
    fn complete<'a>(&'a self, q: &'a str, _: u32) -> BoxFuture<'a, Option<Vec<Completion>>> {
        let fam = "family".starts_with(&q.to_lowercase());
        Box::pin(async move {
            Some(if fam {
                vec![Completion {
                    kind: "group".into(),
                    id: "cat:me/contacts:Family".into(),
                    name: "Family".into(),
                    members: 3,
                    with_email: 2,
                    ..Default::default()
                }]
            } else {
                Vec::new()
            })
        })
    }
    fn expand<'a>(&'a self, g: &'a str) -> BoxFuture<'a, Result<Expanded, String>> {
        Box::pin(async move {
            if g != "cat:me/contacts:Family" {
                return Err("no such group".into());
            }
            Ok(Expanded {
                group: g.into(),
                name: "Family".into(),
                addresses: vec![
                    "Ana <ana@family.example>".into(),
                    "Maya <maya@family.example>".into(),
                ],
                skipped: vec!["Oma".into()],
            })
        })
    }
    fn used(&self, a: Vec<String>) -> BoxFuture<'_, ()> {
        USED.lock().unwrap().extend(a);
        Box::pin(async {})
    }
}

/// What `used` was told (all tests of this binary).
pub static USED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The file chooser: answers what the test set, records what it was asked.
pub struct Picker {
    pub answer: Mutex<Result<Chosen, String>>,
    pub asked: Mutex<Vec<Ask>>,
}

impl Default for Picker {
    fn default() -> Self {
        Picker {
            answer: Mutex::new(Ok(Chosen::Unavailable)),
            asked: Mutex::new(Vec::new()),
        }
    }
}

impl Chooser for Picker {
    fn pick<'a>(&'a self, ask: &'a Ask) -> BoxFuture<'a, Result<Chosen, String>> {
        Box::pin(async move {
            self.asked.lock().unwrap().push(ask.clone());
            self.answer.lock().unwrap().clone()
        })
    }
}

/// Every allowed picture is a 1×1 PNG; nothing leaves the machine.
pub struct FakePictures;

impl crate::ports::pictures::Pictures for FakePictures {
    fn fetch<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Option<(String, Vec<u8>)>> {
        Box::pin(async { Some(("image/png".to_string(), vec![0x89, b'P', b'N', b'G'])) })
    }
}

pub struct NoNet;

impl Lookup for NoNet {
    fn ispdb<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Option<String>> {
        Box::pin(async { None })
    }
    fn autoconfig<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Option<String>> {
        Box::pin(async { None })
    }
    fn srv<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Vec<(String, u16)>> {
        Box::pin(async { Vec::new() })
    }
}

pub struct Servers {
    pub work: Fake,
    pub proton: Fake,
    pub config: Config,
    _tasks: Vec<spectra_rt::JoinHandle<()>>,
}

pub async fn served(n: usize) -> Servers {
    let work = Fake::new("me@work.example", "work-pass", FS::Tls);
    seed::fill(
        &mut work.store.lock().unwrap(),
        "me@work.example",
        now() - 86_400 * 3,
        n,
        "w",
    );
    let mut proton = Fake::new("me@proton.example", "bridge-pass", FS::Starttls);
    proton.condstore = false;
    proton.saves_sent = true;
    proton.gluon = true;
    {
        let mut st = proton.store.lock().unwrap();
        seed::bridge_layout(&mut st);
        seed::fill(&mut st, "me@proton.example", now() - 86_400 * 2, n, "p");
    }
    let (wi, wip) = listen().await;
    let (ws, wsp) = listen().await;
    let (pi, pip) = listen().await;
    let (ps, psp) = listen().await;
    let tasks = vec![
        work.serve_imap(wi),
        work.serve_smtp(ws),
        proton.serve_imap(pi),
        proton.serve_smtp(ps),
    ];
    let server = |port| Server {
        host: "127.0.0.1".into(),
        port,
        security: Security::Tls,
    };
    let mut config = Config::default();
    config.proton.imap_port = pip;
    config.proton.smtp_port = psp;
    config.proton.cert = proton.cert.as_ref().unwrap().pem.clone();
    config.sync.poll_minutes = 1;
    config.accounts = vec![
        AccountConfig {
            name: "work".into(),
            kind: "imap".into(),
            address: "me@work.example".into(),
            aliases: vec!["team@work.example".into()],
            imap: Some(server(wip)),
            smtp: Some(server(wsp)),
            tls_cert: Some(work.cert.as_ref().unwrap().pem.clone()),
            ..Default::default()
        },
        AccountConfig {
            name: "proton".into(),
            kind: "proton".into(),
            address: "me@proton.example".into(),
            ..Default::default()
        },
    ];
    Servers {
        work,
        proton,
        config,
        _tasks: tasks,
    }
}

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

pub struct Running {
    pub notes: Arc<Recorded>,
    pub chooser: Arc<Picker>,
    /// How often the window was to be opened (a notification's Open).
    pub opened: Arc<std::sync::atomic::AtomicUsize>,
    task: std::thread::JoinHandle<anyhow::Result<()>>,
}

/// The service with `config` on `dir` (its socket `s`, its state `state/`).
pub async fn start(dir: &Path, config: Config, secrets: Arc<FakeStore>) -> Running {
    start_with(dir, config, secrets, Arc::new(FakeContacts)).await
}

/// As `start`, with another address book.
pub async fn start_with(
    dir: &Path,
    config: Config,
    secrets: Arc<FakeStore>,
    directory: Arc<dyn Directory>,
) -> Running {
    // Straight in: a locked store takes no `set`.
    for (name, pass) in [("work", "work-pass"), ("proton", "bridge-pass")] {
        secrets
            .items
            .lock()
            .unwrap()
            .insert(format!("mail/{name}"), pass.into());
    }
    let notes = Arc::new(Recorded::default());
    let chooser = Arc::new(Picker::default());
    let opened = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let count = opened.clone();
    let opts = Opts {
        socket: dir.join("s"),
        state_dir: Some(dir.join("state")),
        cache_dir: Some(dir.join("cache")),
        config: Some(config),
        secrets: secrets.clone(),
        lookup: Arc::new(NoNet),
        pictures: Arc::new(FakePictures),
        directory,
        notifier: Some(notes.clone()),
        chooser: Some(chooser.clone()),
        hold: Some(HOLD),
        settle: Some(SETTLE),
        dicts: vec![spell_dir(dir)],
        opener: Some(Arc::new(move || {
            count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        })),
    };
    // Its own thread: serve waits on signals, which is not Send.
    let task = std::thread::spawn(move || spectra_rt::block_on(serve(opts)));
    Running {
        notes,
        chooser,
        opened,
        task,
    }
}

pub async fn client(dir: &Path, role: Role) -> (Link, State) {
    let sock = dir.join("s");
    let mut link = None;
    for _ in 0..100 {
        if let Ok(l) = Link::connect(&sock).await {
            link = Some(l);
            break;
        }
        spectra_rt::time::sleep(Duration::from_millis(50)).await;
    }
    let mut link = link.expect("the service listens");
    let v = link
        .within(WAIT, |m: ServerMsg| match m {
            ServerMsg::Hello { version, .. } => Some(version),
            _ => None,
        })
        .await;
    assert_eq!(v, Some(VERSION));
    link.send(&ClientMsg::Hello {
        client: "test".into(),
        role,
    })
    .await
    .unwrap();
    let s = state_where(&mut link, |_| true).await;
    (link, s)
}

pub async fn state_where(l: &mut Link, ok: impl Fn(&State) -> bool) -> State {
    l.within(WAIT, |m: ServerMsg| match m {
        ServerMsg::State { state } if ok(&state) => Some(state),
        _ => None,
    })
    .await
    .expect("that state in time")
}

/// Sends `m` and returns the first answer `pick` takes.
pub async fn ask<R>(l: &mut Link, m: ClientMsg, pick: impl FnMut(ServerMsg) -> Option<R>) -> R {
    l.send(&m).await.unwrap();
    l.within(WAIT, pick).await.expect("an answer")
}

pub async fn done(l: &mut Link, m: ClientMsg, seq: u64) -> String {
    ask(l, m, |r| match r {
        ServerMsg::Done { seq: s, error } if s == seq => Some(error),
        _ => None,
    })
    .await
}

/// Sends `m`; its `done` error once a state `ok` holds as well (the state
/// may come before the answer).
pub async fn done_and(l: &mut Link, m: ClientMsg, seq: u64, ok: impl Fn(&State) -> bool) -> String {
    let (mut error, mut seen) = (None, false);
    ask(l, m, |r| {
        match r {
            ServerMsg::Done { seq: s, error: e } if s == seq => error = Some(e),
            ServerMsg::State { state } if ok(&state) => seen = true,
            _ => {}
        }
        if seen { error.clone() } else { None }
    })
    .await
}

/// Waits until `ok` holds (polling every 50 ms).
pub async fn until(what: &str, ok: impl Fn() -> bool) {
    for _ in 0..200 {
        if ok() {
            return;
        }
        spectra_rt::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("{what} did not happen");
}

pub async fn stop(mut l: Link, r: Running) {
    l.send(&ClientMsg::Quit).await.unwrap();
    let bye = l
        .within(WAIT, |m: ServerMsg| (m == ServerMsg::Bye).then_some(()))
        .await;
    assert_eq!(bye, Some(()));
    for _ in 0..100 {
        if r.task.is_finished() {
            return r.task.join().unwrap().unwrap();
        }
        spectra_rt::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the service did not stop");
}

/// Tiny Hunspell dictionaries `xx_XX` and `yy_YY` for the spellcheck tests.
fn spell_dir(dir: &Path) -> std::path::PathBuf {
    let d = dir.join("dicts");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(
        d.join("xx_XX.aff"),
        "SET UTF-8\nTRY esianrtolcdugmphbyfvkwz\n",
    )
    .unwrap();
    std::fs::write(d.join("xx_XX.dic"), "3\nhello\nworld\ndocuments\n").unwrap();
    std::fs::write(d.join("yy_YY.aff"), "SET UTF-8\nTRY esianrtolcd\n").unwrap();
    std::fs::write(d.join("yy_YY.dic"), "2\nWelt\nhallo\n").unwrap();
    d
}
