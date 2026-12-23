//! Drafts and the outbox (M5): a mail to send becomes a raw message here;
//! changes and sends wait in the outbox until the provider took them.

mod build;
pub mod groups;
mod read;

pub use build::{Extra, File, Original, Outgoing, build, split_addr};
pub use read::{Read, read};

use super::message::Flags;

/// One thing the provider still has to do.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Op {
    /// Set (`Some`) flags on messages of a mailbox.
    Flags {
        mailbox: String,
        uids: Vec<u32>,
        seen: Option<bool>,
        flagged: Option<bool>,
    },
    Move {
        mailbox: String,
        uids: Vec<u32>,
        to: String,
    },
    /// A label on (`uids` of `mailbox` copied into the tag mailbox) or off
    /// (the tag's copies of `message_ids` deleted), M16.
    Label {
        mailbox: String,
        uids: Vec<u32>,
        tag: String,
        on: bool,
        message_ids: Vec<String>,
    },
    /// A folder or label made (M24): its path's parts, joined with the
    /// server's delimiter.
    CreateBox { parts: Vec<String> },
    /// A box renamed or moved (its children come along).
    RenameBox { from: String, parts: Vec<String> },
    /// A box deleted (the provider decides about its children and mail).
    DeleteBox { path: String },
    /// Send, then keep a copy in Sent (unless the provider does that).
    Send {
        from: String,
        rcpt: Vec<String>,
        raw: Vec<u8>,
    },
    /// A draft's newest version into `mailbox` (the Drafts folder): stored
    /// first, then every older copy with the same Message-ID goes.
    SaveDraft {
        mailbox: String,
        message_id: String,
        raw: Vec<u8>,
    },
    /// Every copy of a draft goes (discarded, or sent).
    DropDraft { mailbox: String, message_id: String },
}

impl Op {
    /// The draft this op saves or drops.
    pub fn draft_key(&self) -> Option<&str> {
        match self {
            Op::SaveDraft { message_id, .. } | Op::DropDraft { message_id, .. } => Some(message_id),
            _ => None,
        }
    }

    /// The flags a message has after this op.
    pub fn apply(&self, f: &mut Flags) {
        if let Op::Flags { seen, flagged, .. } = self {
            if let Some(s) = seen {
                f.seen = *s;
            }
            if let Some(x) = flagged {
                f.flagged = *x;
            }
        }
    }
}
