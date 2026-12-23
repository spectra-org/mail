//! The service protocol: line JSON over the service's Unix socket
//! (`paths::socket`), every message an object with a `type`. See
//! docs/protocol.md.
//!
//! A client says `hello` with its role: the `app` (the Mail window) and the
//! `cli` get everything; a `host` (a shell piece, none yet: M1) gets the
//! accounts and counts only, never a sender, subject, address or body.

use serde::{Deserialize, Serialize};

/// Bumped on any change a peer of another version could misread.
pub const VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    App,
    #[default]
    Cli,
    Host,
}

impl Role {
    pub fn sees_mail(self) -> bool {
        self != Role::Host
    }
}

/// What a `pick` asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PickKind {
    /// Files to attach, several at once.
    Open,
    /// Where to save one file.
    Save,
    /// A folder (to save every attachment in).
    Folder,
}

/// A new mail the window is to open with (`compose --to`, a `mailto:` URL):
/// the fields of a draft the compose window fills in.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NewMail {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub to: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cc: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub bcc: Vec<String>,
    /// A group of Contacts to write to (`compose --group <id>`).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub group: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub subject: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// The launcher's XDG activation token (a `mailto:` link opened from
    /// another app): the window it opens takes the focus with it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub activation: String,
}

mod client;
mod server;
#[cfg(test)]
mod tests;

pub use client::ClientMsg;
pub use server::{ServerMsg, Spelling, State};
