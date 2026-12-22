//! A draft into a raw RFC 5322 message: headers for replies and forwards,
//! the account's identity and signature.

use mail_builder::MessageBuilder;
use mail_builder::headers::address::Address as BAddress;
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

pub struct Outgoing {
    pub raw: Vec<u8>,
    pub from: String,
    pub rcpt: Vec<String>,
    pub message_id: String,
}

fn list(v: &[String]) -> Vec<String> {
    v.iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Builds the message; `Err` names what is missing.
pub fn build(
    d: &Draft,
    account: &Account,
    reply: Option<&Original>,
    forward: Option<&Original>,
    now: i64,
) -> Result<Outgoing, &'static str> {
    let from = if d.from.is_empty() {
        account.address.clone()
    } else {
        d.from.clone()
    };
    if !account.owns(&from) {
        return Err("not_your_address");
    }
    let (to, cc, bcc) = (list(&d.to), list(&d.cc), list(&d.bcc));
    let rcpt: Vec<String> = to.iter().chain(&cc).chain(&bcc).cloned().collect();
    if rcpt.is_empty() {
        return Err("no_recipient");
    }
    if rcpt.iter().any(|r| !r.contains('@')) {
        return Err("bad_recipient");
    }
    let domain = from.rsplit('@').next().unwrap_or("localhost");
    let message_id = format!("{}.{}@{}", now, fastrand_id(&from, now), domain);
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
    if !account.signature.is_empty() && !text.contains(&account.signature) {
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
        .to(to
            .iter()
            .map(|a| BAddress::new_address(None::<String>, a.clone()))
            .collect::<Vec<_>>())
        .subject(subject)
        .message_id(message_id.clone())
        .date(now)
        .text_body(text);
    if !cc.is_empty() {
        m = m.cc(cc
            .iter()
            .map(|a| BAddress::new_address(None::<String>, a.clone()))
            .collect::<Vec<_>>());
    }
    if let Some(o) = reply {
        let mut refs = o.references.clone();
        refs.push(o.message_id.clone());
        m = m.in_reply_to(o.message_id.clone()).references(refs);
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
        let out = build(&d, &account(), Some(&o), None, 1_798_000_000).unwrap();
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
    fn refuses_what_is_wrong() {
        let a = account();
        let mut d = Draft::default();
        assert_eq!(build(&d, &a, None, None, 0).err(), Some("no_recipient"));
        d.to = vec!["x@y".into()];
        d.from = "other@else.example".into();
        assert_eq!(build(&d, &a, None, None, 0).err(), Some("not_your_address"));
    }
}
