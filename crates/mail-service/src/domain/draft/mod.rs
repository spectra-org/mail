//! Drafts and the outbox (M5): a mail to send becomes a raw message here;
//! changes and sends wait in the outbox until the provider took them.

mod build;

pub use build::{Original, Outgoing, build};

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
    /// Send, then keep a copy in Sent (unless the provider does that).
    Send {
        from: String,
        rcpt: Vec<String>,
        raw: Vec<u8>,
    },
}

impl Op {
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
