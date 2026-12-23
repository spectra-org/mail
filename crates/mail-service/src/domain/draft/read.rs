//! A saved draft back into what the window edits: the addresses as
//! "Name <addr>" (then what was not an address yet, `UNFINISHED`), the
//! subject, the text, what it answers, its key.

use mail_parser::{Address, HeaderValue, MessageParser};
use spectra_mail_core::model::Draft;

use super::build::UNFINISHED;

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
    // A parser of its own: one with a header map parses only what it names.
    let aside = UNFINISHED
        .into_iter()
        .fold(MessageParser::new(), |p, h| p.header_text(h))
        .parse_headers(raw)?;
    let first = |h: &HeaderValue<'_>| h.as_text().map(str::to_string);
    let mut draft = Draft {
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
    };
    for (name, v) in UNFINISHED
        .into_iter()
        .zip([&mut draft.to, &mut draft.cc, &mut draft.bcc])
    {
        let rest = aside.header(name).and_then(first).unwrap_or_default();
        v.extend(
            rest.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string),
        );
    }
    Some(Read {
        draft,
        in_reply_to: first(m.in_reply_to()).unwrap_or_default(),
    })
}
