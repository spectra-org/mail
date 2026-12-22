//! Messages: the envelope the lists need, flags, and the parts of a body.
//! A message belongs to one account and is known there by its mailbox and
//! the provider's id in it (an IMAP UID).

pub mod parse;

pub use parse::{Parsed, parse};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    pub seen: bool,
    pub flagged: bool,
    pub answered: bool,
    pub draft: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Address {
    pub name: String,
    pub addr: String,
}

impl Address {
    /// The name, else the address's local part.
    pub fn shown(&self) -> String {
        if !self.name.is_empty() {
            return self.name.clone();
        }
        self.addr.split('@').next().unwrap_or_default().to_string()
    }
}

/// A message as the lists and threads need it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Envelope {
    pub account: String,
    pub mailbox: String,
    /// The provider's id in the mailbox (an IMAP UID).
    pub uid: u32,
    /// `Message-ID`, without angle brackets; made up when missing.
    pub message_id: String,
    pub in_reply_to: Option<String>,
    pub references: Vec<String>,
    pub from: Address,
    pub to: Vec<Address>,
    pub cc: Vec<Address>,
    pub subject: String,
    /// Seconds since the epoch.
    pub date: i64,
    pub flags: Flags,
    pub size: u32,
    pub attachments: bool,
    /// From a list or a machine (`is:person` leaves it out).
    pub bulk: bool,
    /// The start of the text (when the body is known).
    pub snippet: String,
    /// The provider's thread id when it has one (Gmail's X-GM-THRID).
    pub thread_hint: Option<String>,
}
