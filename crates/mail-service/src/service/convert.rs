//! The store's messages as the window gets them.

use spectra_mail_core::model::Message;

use crate::domain::message::{Address, Parsed};
use crate::ports::store::Stored;

pub fn wire_id(s: &Stored) -> String {
    format!("{}:{}", s.envelope.account, s.id)
}

/// `<account>:<n>` → n.
pub fn store_id(wire: &str) -> Option<i64> {
    wire.rsplit_once(':').and_then(|(_, n)| n.parse().ok())
}

fn addrs(v: &[Address]) -> Vec<String> {
    v.iter().map(Address::shown).collect()
}

pub fn message(s: &Stored, parsed: Option<&Parsed>) -> Message {
    let e = &s.envelope;
    Message {
        id: wire_id(s),
        account: e.account.clone(),
        from_name: e.from.name.clone(),
        from_addr: e.from.addr.clone(),
        snippet: e.snippet.clone(),
        to: addrs(&e.to),
        cc: addrs(&e.cc),
        subject: e.subject.clone(),
        date: e.date,
        unread: !e.flags.seen,
        flagged: e.flags.flagged,
        message_id: e.message_id.clone(),
        references: e.references.clone(),
        draft: e.flags.draft,
        attachments: parsed.map(|p| p.attachments.clone()).unwrap_or_default(),
        body: None,
    }
}
