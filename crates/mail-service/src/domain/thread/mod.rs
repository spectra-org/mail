//! Threads per account (M6): the provider's thread id when it gives one,
//! else the root of the References chain, else In-Reply-To, else the
//! message itself. Never merged across accounts.

use super::message::Envelope;

/// The thread key of a message.
pub fn key(e: &Envelope) -> String {
    if let Some(t) = &e.thread_hint {
        return format!("t:{t}");
    }
    let root = e
        .references
        .first()
        .or(e.in_reply_to.as_ref())
        .unwrap_or(&e.message_id);
    format!("m:{root}")
}

/// `Re: Re: AW: x` → `x`: the subject a reply keeps.
pub fn base_subject(s: &str) -> &str {
    let mut s = s.trim();
    loop {
        let lower = s.to_ascii_lowercase();
        let cut = ["re:", "aw:", "fwd:", "fw:", "wg:"]
            .iter()
            .find(|p| lower.starts_with(*p))
            .map(|p| p.len());
        match cut {
            Some(n) => s = s[n..].trim_start(),
            None => return s,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replies_share_the_root() {
        let a = Envelope {
            message_id: "a@x".into(),
            ..Default::default()
        };
        let b = Envelope {
            message_id: "b@x".into(),
            in_reply_to: Some("a@x".into()),
            references: vec!["a@x".into()],
            ..Default::default()
        };
        let c = Envelope {
            message_id: "c@x".into(),
            in_reply_to: Some("b@x".into()),
            references: vec!["a@x".into(), "b@x".into()],
            ..Default::default()
        };
        assert_eq!(key(&a), key(&b));
        assert_eq!(key(&b), key(&c));
        assert_eq!(base_subject("Re: AW: Fwd:  Tickets"), "Tickets");
    }
}
