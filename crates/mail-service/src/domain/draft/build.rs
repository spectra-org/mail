//! A draft into a raw RFC 5322 message: headers for replies and forwards,
//! the account's identity and signature.

use mail_builder::MessageBuilder;
use mail_builder::headers::address::Address as BAddress;
use mail_builder::headers::text::Text;
use spectra_mail_core::model::Draft;

use crate::domain::account::Account;
use crate::domain::thread::base_subject;

/// What a reply or forward needs of the mail it answers.
#[derive(Clone, Debug, Default)]
pub struct Original {
    pub message_id: String,
    pub references: Vec<String>,
    pub subject: String,
}

/// A file attached to an outgoing mail.
#[derive(Clone, Debug, Default)]
pub struct File {
    pub name: String,
    pub mime: String,
    pub bytes: Vec<u8>,
}

/// "Ana <ana@x.example>" or "ana@x.example" into (name, address).
pub fn split_addr(s: &str) -> (String, String) {
    let s = s.trim();
    match (s.rfind('<'), s.rfind('>')) {
        (Some(a), Some(b)) if a < b => (
            s[..a].trim().trim_matches('"').to_string(),
            s[a + 1..b].trim().to_string(),
        ),
        _ => (String::new(), s.to_string()),
    }
}

/// `local@domain` as strict parsers (Bridge's Gluon) take it: both parts
/// there, no spaces or specials, no empty dot-atoms.
pub fn is_address(a: &str) -> bool {
    let Some((local, domain)) = a.rsplit_once('@') else {
        return false;
    };
    let atom = |s: &str| {
        !s.is_empty()
            && !s.split('.').any(str::is_empty)
            && !s
                .chars()
                .any(|c| c.is_whitespace() || c.is_control() || "<>()[],;:\\\"@".contains(c))
    };
    atom(local) && atom(domain)
}

/// The private headers that keep what a draft's To/Cc/Bcc held that is
/// not an address yet (half typed): never in To/Cc/Bcc, Bridge refuses it.
pub const UNFINISHED: [&str; 3] = [
    "X-Spectra-Draft-To",
    "X-Spectra-Draft-Cc",
    "X-Spectra-Draft-Bcc",
];

/// (the addresses, the rest as typed).
fn finished(v: &[String]) -> (Vec<String>, Vec<String>) {
    v.iter()
        .filter(|s| !s.trim().is_empty())
        .cloned()
        .partition(|s| is_address(&split_addr(s).1))
}

fn addresses(v: &[String]) -> Vec<BAddress<'static>> {
    v.iter()
        .map(|s| {
            let (n, a) = split_addr(s);
            BAddress::new_address((!n.is_empty()).then_some(n), a)
        })
        .collect()
}

pub struct Outgoing {
    pub raw: Vec<u8>,
    pub from: String,
    pub rcpt: Vec<String>,
    pub message_id: String,
}

fn list(v: &[String]) -> Vec<String> {
    v.iter()
        .map(|s| split_addr(s).1)
        .filter(|s| !s.is_empty())
        .collect()
}

/// What else goes into the message: its files, and whether it is a draft
/// (`draft`: its Message-ID, kept across saves). A draft keeps its Bcc
/// header, gets no signature yet and may have no recipient.
#[derive(Clone, Copy, Debug, Default)]
pub struct Extra<'a> {
    pub files: &'a [File],
    pub draft: Option<&'a str>,
}

/// Builds the message; `Err` names what is missing.
pub fn build(
    d: &Draft,
    account: &Account,
    reply: Option<&Original>,
    forward: Option<&Original>,
    now: i64,
    extra: Extra<'_>,
) -> Result<Outgoing, &'static str> {
    let from = if d.from.is_empty() {
        account.address.clone()
    } else {
        d.from.clone()
    };
    if !account.owns(&from) {
        return Err("not_your_address");
    }
    let mut d = d.clone();
    let mut aside = [Vec::new(), Vec::new(), Vec::new()];
    if extra.draft.is_some() {
        for (v, rest) in [&mut d.to, &mut d.cc, &mut d.bcc]
            .into_iter()
            .zip(&mut aside)
        {
            (*v, *rest) = finished(v);
        }
    }
    let d = &d;
    let (to, cc, bcc) = (list(&d.to), list(&d.cc), list(&d.bcc));
    let rcpt: Vec<String> = to.iter().chain(&cc).chain(&bcc).cloned().collect();
    if extra.draft.is_none() {
        if rcpt.is_empty() {
            return Err("no_recipient");
        }
        if rcpt.iter().any(|r| !is_address(r)) {
            return Err("bad_recipient");
        }
    }
    let domain = from.rsplit('@').next().unwrap_or("localhost");
    let message_id = match extra.draft {
        Some(id) if !id.is_empty() => id.to_string(),
        _ => format!("{}.{}@{}", now, fastrand_id(&from, now), domain),
    };
    let mut subject = d.subject.clone();
    if let Some(o) = reply
        && subject.trim().is_empty()
    {
        subject = format!("Re: {}", base_subject(&o.subject));
    }
    if let Some(o) = forward
        && subject.trim().is_empty()
    {
        subject = format!("Fwd: {}", base_subject(&o.subject));
    }
    let mut text = d.text.clone();
    if extra.draft.is_none() && !account.signature.is_empty() && !text.contains(&account.signature)
    {
        text.push_str("\n\n-- \n");
        text.push_str(&account.signature);
    }
    let sender: BAddress = if account.display_name.is_empty() {
        BAddress::new_address(None::<String>, from.clone())
    } else {
        BAddress::new_address(Some(account.display_name.clone()), from.clone())
    };
    let mut m = MessageBuilder::new()
        .from(sender)
        .subject(subject)
        .message_id(message_id.clone())
        .date(now)
        .text_body(text);
    if !to.is_empty() {
        m = m.to(addresses(&d.to));
    }
    if !cc.is_empty() {
        m = m.cc(addresses(&d.cc));
    }
    if extra.draft.is_some() && !bcc.is_empty() {
        m = m.bcc(addresses(&d.bcc));
    }
    for (name, rest) in UNFINISHED.into_iter().zip(&aside) {
        if !rest.is_empty() {
            m = m.header(name, Text::new(rest.join(", ")));
        }
    }
    if let Some(o) = reply {
        let mut refs = o.references.clone();
        refs.push(o.message_id.clone());
        m = m.in_reply_to(o.message_id.clone()).references(refs);
    }
    for f in extra.files {
        m = m.attachment(f.mime.clone(), f.name.clone(), f.bytes.clone());
    }
    let raw = m.write_to_vec().map_err(|_| "build_failed")?;
    Ok(Outgoing {
        raw,
        from,
        rcpt,
        message_id,
    })
}

fn fastrand_id(seed: &str, now: i64) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    seed.hash(&mut h);
    now.hash(&mut h);
    std::process::id().hash(&mut h);
    std::time::SystemTime::now().hash(&mut h);
    h.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use spectra_mail_core::config::AccountConfig;

    fn account() -> Account {
        Account::from_config(
            &AccountConfig {
                name: "w".into(),
                address: "me@work.example".into(),
                display_name: Some("Sam".into()),
                signature: Some("Sam".into()),
                ..Default::default()
            },
            0,
            false,
        )
    }

    #[test]
    fn a_reply_carries_the_thread() {
        let d = Draft {
            to: vec!["maya@example.org".into()],
            text: "Sounds good".into(),
            ..Default::default()
        };
        let o = Original {
            message_id: "b@x".into(),
            references: vec!["a@x".into()],
            subject: "Re: Tickets".into(),
        };
        let out = build(
            &d,
            &account(),
            Some(&o),
            None,
            1_798_000_000,
            Extra::default(),
        )
        .unwrap();
        let p = crate::domain::message::parse(&out.raw).unwrap();
        assert_eq!(p.subject, "Re: Tickets");
        assert_eq!(p.in_reply_to.as_deref(), Some("b@x"));
        assert_eq!(p.references, ["a@x", "b@x"]);
        assert_eq!(p.from.addr, "me@work.example");
        assert!(
            p.text.contains("Sounds good") && p.text.replace("\r\n", "\n").contains("-- \nSam")
        );
        assert_eq!(out.rcpt, ["maya@example.org"]);
    }

    #[test]
    fn a_draft_keeps_its_key_bcc_and_files_and_reads_back() {
        let d = Draft {
            to: vec!["Ana Lima <ana@example.org>".into()],
            bcc: vec!["boss@example.org".into()],
            subject: "Plan".into(),
            text: "Half done".into(),
            ..Default::default()
        };
        let files = [File {
            name: "plan.pdf".into(),
            mime: "application/pdf".into(),
            bytes: b"%PDF".to_vec(),
        }];
        let extra = Extra {
            files: &files,
            draft: Some("d1@work.example"),
        };
        let out = build(&d, &account(), None, None, 1_798_000_000, extra).unwrap();
        assert_eq!(out.message_id, "d1@work.example");
        let r = super::super::read(&out.raw).unwrap();
        assert_eq!(r.draft.to, ["Ana Lima <ana@example.org>"]);
        assert_eq!(r.draft.bcc, ["boss@example.org"]);
        assert_eq!(r.draft.subject, "Plan");
        assert_eq!(r.draft.text, "Half done", "no signature in a draft");
        assert_eq!(r.draft.draft_id, "d1@work.example");
        let p = crate::domain::message::parse(&out.raw).unwrap();
        assert_eq!(p.attachments[0].name, "plan.pdf");
        // No recipient yet is fine for a draft, not for a send.
        let empty = Draft::default();
        assert!(build(&empty, &account(), None, None, 0, extra).is_ok());
        assert_eq!(
            build(&empty, &account(), None, None, 0, Extra::default()).err(),
            Some("no_recipient")
        );
    }

    #[test]
    fn a_sent_mail_has_no_bcc_header_and_names_stay() {
        let d = Draft {
            to: vec!["Ana Lima <ana@example.org>".into()],
            bcc: vec!["boss@example.org".into()],
            text: "Hi".into(),
            ..Default::default()
        };
        let out = build(&d, &account(), None, None, 0, Extra::default()).unwrap();
        assert_eq!(out.rcpt, ["ana@example.org", "boss@example.org"]);
        let r = super::super::read(&out.raw).unwrap();
        assert!(r.draft.bcc.is_empty());
        assert_eq!(r.draft.to, ["Ana Lima <ana@example.org>"]);
    }

    #[test]
    fn a_half_typed_recipient_stays_out_of_the_address_headers() {
        let d = Draft {
            to: vec!["Maya <maya@x.example>".into(), "mayab".into()],
            cc: vec!["ana li".into(), "ana@".into()],
            bcc: vec!["Zoë Ü".into()],
            ..Default::default()
        };
        let extra = Extra {
            draft: Some("d1@work.example"),
            ..Default::default()
        };
        let out = build(&d, &account(), None, None, 0, extra).unwrap();
        let p = crate::domain::message::parse(&out.raw).unwrap();
        assert_eq!(p.to.len(), 1);
        assert_eq!(p.to[0].addr, "maya@x.example");
        assert!(p.cc.is_empty());
        let r = super::super::read(&out.raw).unwrap();
        assert_eq!(r.draft.to, ["Maya <maya@x.example>", "mayab"]);
        assert_eq!(r.draft.cc, ["ana li", "ana@"]);
        assert_eq!(r.draft.bcc, ["Zoë Ü"]);
        // Sending it is refused instead.
        assert_eq!(
            build(&d, &account(), None, None, 0, Extra::default()).err(),
            Some("bad_recipient")
        );
    }

    #[test]
    fn addresses_as_bridge_takes_them() {
        for ok in ["a@b", "ana.lima@x.example", "a+tag@x-y.example"] {
            assert!(is_address(ok), "{ok}");
        }
        for bad in [
            "mayab", "ana@", "@x", "a b@x", "a@x..y", ".a@x", "a@b@c", "",
        ] {
            assert!(!is_address(bad), "{bad}");
        }
    }

    #[test]
    fn refuses_what_is_wrong() {
        let a = account();
        let mut d = Draft::default();
        assert_eq!(
            build(&d, &a, None, None, 0, Extra::default()).err(),
            Some("no_recipient")
        );
        d.to = vec!["x@y".into()];
        d.from = "other@else.example".into();
        assert_eq!(
            build(&d, &a, None, None, 0, Extra::default()).err(),
            Some("not_your_address")
        );
    }
}
