//! A fake of Proton Mail Bridge's gRPC control (what Bridge's own window
//! and Mail's sign-in use, M12): `grpcServerConfig.json` in a settings
//! folder, TLS on a unix socket, the token checked, and the login with a
//! one-time code and a mailbox password as Bridge runs it (events on the
//! one stream). Made-up users only; never a real Bridge.

mod serve;
mod wire;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::tls::Cert;

/// A Proton user the fake knows.
#[derive(Clone, Debug)]
pub struct ProtonUser {
    pub address: String,
    pub password: String,
    /// Asks for this one-time code when set.
    pub code: Option<String>,
    /// Asks for this mailbox password when set.
    pub mailbox_password: Option<String>,
    /// The Bridge password the user gets (the fake IMAP's).
    pub bridge_password: String,
    pub addresses: Vec<String>,
}

#[derive(Default)]
struct Login {
    user: Option<usize>,
    /// "code" | "second" while it waits.
    stage: &'static str,
}

/// The fake. `log` has the calls (method names only, never a secret).
#[derive(Clone)]
pub struct Control {
    pub users: Arc<Vec<ProtonUser>>,
    /// Says "no keychain" instead of signing in.
    pub no_keychain: bool,
    /// The IMAP certificate `ExportTLSCertificates` writes (Bridge 3 keeps
    /// it in its vault; there is no cert.pem until it is exported).
    pub imap_cert: Option<String>,
    /// The users Bridge has signed in (indexes into `users`).
    pub signed: Arc<Mutex<Vec<usize>>>,
    pub log: Arc<Mutex<Vec<String>>>,
    cert: Arc<Cert>,
    token: String,
    login: Arc<Mutex<Login>>,
    stream: Arc<Mutex<Option<spectra_rt::sync::mpsc::UnboundedSender<bytes::Bytes>>>>,
}

impl Control {
    pub fn new(users: Vec<ProtonUser>) -> Control {
        Control {
            users: Arc::new(users),
            no_keychain: false,
            imap_cert: None,
            signed: Arc::default(),
            log: Arc::default(),
            cert: Arc::new(Cert::self_signed()),
            token: format!("token-{}", std::process::id()),
            login: Arc::default(),
            stream: Arc::default(),
        }
    }

    pub fn with_imap_cert(mut self, pem: Option<String>) -> Control {
        self.imap_cert = pem;
        self
    }

    /// Serves on `<dir>/bridge.sock` and writes `<dir>/grpcServerConfig.json`
    /// as Bridge does; runs until the task is aborted (`abort()`).
    pub fn serve(self, dir: &Path) -> std::io::Result<spectra_rt::JoinHandle<()>> {
        std::fs::create_dir_all(dir)?;
        let socket: PathBuf = dir.join("bridge.sock");
        let _ = std::fs::remove_file(&socket);
        let listener = spectra_rt::net::UnixListener::bind(&socket)?;
        let config = serde_json::json!({
            "port": 0,
            "cert": self.cert.pem,
            "token": self.token,
            "fileSocketPath": socket.to_string_lossy(),
        });
        std::fs::write(dir.join("grpcServerConfig.json"), config.to_string())?;
        Ok(spectra_rt::spawn(serve::accept(self, listener)))
    }
}
