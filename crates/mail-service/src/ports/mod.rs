//! The ports (M2): traits only. Providers implement `remote`, `push` and
//! `send` (registered in `adapters/mod.rs`); the store and its index,
//! autodetect's lookups, notifications and the file chooser are adapters too.

pub mod chooser;
pub mod directory;
pub mod discover;
pub mod index;
pub mod notify;
pub mod pictures;
pub mod provider;
pub mod push;
pub mod remote;
pub mod send;
pub mod signin;
pub mod store;

use std::fmt;

/// Why a provider call failed, in the words the window shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RemoteError {
    /// The password was refused (or none is there): sign in again.
    Auth,
    /// The server can't be reached (or went away).
    Network(String),
    /// The certificate isn't the one trusted.
    Tls(String),
    /// The server said no, or said something we don't understand.
    Protocol(String),
}

impl fmt::Display for RemoteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RemoteError::Auth => f.write_str("the server refused the sign-in"),
            RemoteError::Network(e) => write!(f, "can't reach the server: {e}"),
            RemoteError::Tls(e) => write!(f, "untrusted certificate: {e}"),
            RemoteError::Protocol(e) => write!(f, "the server said: {e}"),
        }
    }
}

impl std::error::Error for RemoteError {}

pub type Result<T> = std::result::Result<T, RemoteError>;
