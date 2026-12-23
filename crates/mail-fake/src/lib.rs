//! A fake mail server: IMAP (LOGIN, LIST with SPECIAL-USE, SELECT, UID
//! FETCH/STORE/MOVE/COPY/SEARCH/EXPUNGE, APPEND, IDLE, CONDSTORE optional,
//! STARTTLS) and SMTP submission (STARTTLS, AUTH PLAIN/LOGIN) delivering
//! into its own mailboxes. Plain TCP on 127.0.0.1, TLS from the first byte,
//! or STARTTLS like Proton Mail Bridge, on a self-signed certificate.
//! Made-up mail only (`seed`).

pub mod control;
pub mod demo;
pub mod imap;
pub mod seed;
pub mod smtp;
pub mod store;
pub mod tls;

use std::sync::{Arc, Mutex};

pub use store::{FakeBox, FakeMsg, Store};

/// How a server is secured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Security {
    Plain,
    Tls,
    Starttls,
}

/// What the fake serves: one account's mailboxes and its sign-in.
#[derive(Clone)]
pub struct Fake {
    pub store: Arc<Mutex<Store>>,
    pub user: String,
    pub password: String,
    pub security: Security,
    pub cert: Option<Arc<tls::Cert>>,
    /// Offer CONDSTORE (Bridge doesn't).
    pub condstore: bool,
    /// Keep a copy of what SMTP sends in Sent (Bridge does).
    pub saves_sent: bool,
    /// Live checks: what SMTP accepted is appended here (the envelope's
    /// recipients, then the headers).
    pub sent_log: Option<std::path::PathBuf>,
    /// Play Bridge's Gluon: refuse an APPEND with an address lacking `@`
    /// and keep what it refused in "Recovered Messages" (`imap::gluon`).
    pub gluon: bool,
    /// Every APPEND answered NO (a provider refusing a draft).
    pub refuse_appends: Arc<std::sync::atomic::AtomicBool>,
    /// Every IMAP command line seen (passwords blanked), for the tests.
    pub log: Arc<Mutex<Vec<String>>>,
    /// Woken on every change: IDLE sessions tell their client.
    pub changed: Arc<spectra_rt::sync::Notify>,
    /// Refuses this many LOGINs whatever the password (Bridge answers
    /// "no such user" until it has loaded its users).
    pub refuse_logins: Arc<std::sync::atomic::AtomicUsize>,
}

impl Fake {
    pub fn new(user: &str, password: &str, security: Security) -> Fake {
        Fake {
            store: Arc::new(Mutex::new(Store::standard())),
            user: user.into(),
            password: password.into(),
            security,
            cert: (security != Security::Plain).then(|| Arc::new(tls::Cert::self_signed())),
            condstore: true,
            saves_sent: false,
            sent_log: None,
            gluon: false,
            refuse_appends: Arc::default(),
            log: Arc::default(),
            changed: Arc::new(spectra_rt::sync::Notify::new()),
            refuse_logins: Arc::default(),
        }
    }

    /// Adds a message to a mailbox (as if it arrived) and wakes IDLE.
    pub fn deliver(&self, mailbox: &str, raw: &[u8], flags: &[&str]) -> u32 {
        let uid = self.store.lock().unwrap().append(mailbox, raw, flags);
        self.changed.notify_waiters();
        uid
    }

    pub fn commands(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }

    /// Serves IMAP on `listener` until dropped.
    pub fn serve_imap(&self, listener: spectra_rt::tcp::TcpListener) -> spectra_rt::JoinHandle<()> {
        spectra_rt::spawn(imap::serve(self.clone(), listener))
    }

    pub fn serve_smtp(&self, listener: spectra_rt::tcp::TcpListener) -> spectra_rt::JoinHandle<()> {
        spectra_rt::spawn(smtp::serve(self.clone(), listener))
    }
}

/// A listener on a free port of 127.0.0.1.
pub async fn listen() -> (spectra_rt::tcp::TcpListener, u16) {
    let l = spectra_rt::tcp::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let port = l.local_addr().expect("addr").port();
    (l, port)
}
