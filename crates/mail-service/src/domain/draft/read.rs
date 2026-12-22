//! A saved draft back into what the window edits: the addresses as
//! "Name <addr>", the subject, the text, what it answers, its key.

use mail_parser::{Address, HeaderValue, MessageParser};
use spectra_mail_core::model::Draft;

/// What a raw draft holds; `in_reply_to`: the Message-ID it answers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Read {
    pub draft: Draft,
    pub in_reply_to: String,
}

fn shown(a: Option<&Address<'_>>) -> Vec<String> {
    a.map(|a| {
        a.iter()
            .filter_map(|x| {
                let addr = x.address()?.to_string();
                Some(match x.name() {
                    Some(n) if !n.is_empty() => format!("{n} <{addr}>"),
                    _ => addr,
                })
            })
            .collect()
    })
    .unwrap_or_default()
}

pub fn read(raw: &[u8]) -> Option<Read> {
    let m = MessageParser::default().parse(raw)?;
    let first = |h: &HeaderValue<'_>| h.as_text().map(str::to_string);
    Some(Read {
        draft: Draft {
            from: m
                .from()
                .and_then(|a| a.first())
                .and_then(|a| a.address())
                .unwrap_or_default()
                .to_string(),
            to: shown(m.to()),
            cc: shown(m.cc()),
            bcc: shown(m.bcc()),
            subject: m.subject().unwrap_or_default().to_string(),
            text: m
                .body_text(0)
                .map(|t| t.trim_end().to_string())
                .unwrap_or_default(),
            draft_id: m.message_id().unwrap_or_default().to_string(),
            ..Default::default()
        },
        in_reply_to: first(m.in_reply_to()).unwrap_or_default(),
    })
}
