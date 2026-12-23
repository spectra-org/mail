//! A raw RFC 5322 message into the envelope's fields and its parts.

use mail_parser::{Address as PAddress, MessageParser, MimeHeaders};

use super::Address;
use crate::domain::category::{Category, Signals, classify};
use spectra_mail_core::model::Attachment;

/// What a raw message holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Parsed {
    pub message_id: String,
    pub in_reply_to: Option<String>,
    pub references: Vec<String>,
    pub from: Address,
    pub to: Vec<Address>,
    pub cc: Vec<Address>,
    pub reply_to: Vec<Address>,
    pub subject: String,
    pub date: i64,
    pub text: String,
    pub html: Option<String>,
    pub attachments: Vec<Attachment>,
    /// Inline parts by Content-ID: (mime, bytes), for `cid:` images.
    pub inline: Vec<(String, String, Vec<u8>)>,
    /// From a list or a machine, not a person (a newsletter, a receipt).
    pub bulk: bool,
    /// The inbox category its header suggests (M16).
    pub category: Category,
}

fn addresses(a: Option<&PAddress<'_>>) -> Vec<Address> {
    let Some(a) = a else { return Vec::new() };
    a.iter()
        .map(|x| Address {
            name: x.name().unwrap_or_default().trim().to_string(),
            addr: x.address().unwrap_or_default().trim().to_string(),
        })
        .filter(|x| !x.addr.is_empty())
        .collect()
}

fn ids(v: &mail_parser::HeaderValue<'_>) -> Vec<String> {
    v.as_text_list()
        .map(|l| {
            l.iter()
                .map(|s| s.trim_matches(['<', '>']).to_string())
                .collect()
        })
        .or_else(|| {
            v.as_text()
                .map(|s| vec![s.trim_matches(['<', '>']).to_string()])
        })
        .unwrap_or_default()
}

/// A list's or a machine's mail: list headers, `Auto-Submitted`, a bulk
/// `Precedence`, or a no-reply sender.
fn bulk(m: &mail_parser::Message<'_>) -> bool {
    let has = |h: &str| m.header_raw(h).is_some_and(|v| !v.trim().is_empty());
    let auto = m
        .header_raw("Auto-Submitted")
        .is_some_and(|v| !v.trim().eq_ignore_ascii_case("no"));
    let precedence = m.header_raw("Precedence").is_some_and(|v| {
        matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "bulk" | "list" | "junk"
        )
    });
    let local = addresses(m.from())
        .first()
        .map(|a| {
            a.addr
                .split('@')
                .next()
                .unwrap_or_default()
                .to_ascii_lowercase()
        })
        .unwrap_or_default()
        .replace(['-', '_', '.'], "");
    has("List-Id")
        || has("List-Unsubscribe")
        || auto
        || precedence
        || matches!(local.as_str(), "noreply" | "donotreply" | "mailerdaemon")
}

/// Headers only marketing senders set (Mailchimp, SendGrid, Klaviyo,
/// Salesforce, Braze, Mailgun campaigns, HubSpot, CleverReach, Brevo).
const MARKETING: [&str; 10] = [
    "X-Mailchimp-Campaign",
    "X-MC-User",
    "X-Campaign",
    "X-CampaignID",
    "X-SFMC-Stack",
    "X-Klaviyo-Message-Id",
    "X-Braze-Campaign",
    "X-Mailgun-Tag",
    "X-HubSpot-Campaign",
    "X-Sib-Id",
];

fn category(m: &mail_parser::Message<'_>) -> Category {
    let has = |h: &str| m.header_raw(h).is_some_and(|v| !v.trim().is_empty());
    let list = has("List-Id") || has("List-Unsubscribe");
    classify(&Signals {
        from: addresses(m.from())
            .first()
            .map(|a| a.addr.clone())
            .unwrap_or_default(),
        subject: m.subject().unwrap_or_default().to_string(),
        list,
        marketing: MARKETING.iter().any(|h| has(h)),
        machine: bulk(m) && !list,
    })
}

/// Parses `raw`; `None` when it is no message at all.
pub fn parse(raw: &[u8]) -> Option<Parsed> {
    let m = MessageParser::default().parse(raw)?;
    let mut p = Parsed {
        message_id: m.message_id().unwrap_or_default().to_string(),
        in_reply_to: ids(m.in_reply_to()).into_iter().next(),
        references: ids(m.references()),
        from: addresses(m.from()).into_iter().next().unwrap_or_default(),
        to: addresses(m.to()),
        cc: addresses(m.cc()),
        reply_to: addresses(m.reply_to()),
        subject: m.subject().unwrap_or_default().to_string(),
        date: m.date().map(|d| d.to_timestamp()).unwrap_or(0),
        text: m.body_text(0).map(|t| t.into_owned()).unwrap_or_default(),
        // Only a real HTML part: mail-parser makes one up from plain text.
        html: m
            .html_part(0)
            .filter(|p| matches!(p.body, mail_parser::PartType::Html(_)))
            .and(m.body_html(0))
            .map(|t| t.into_owned()),
        bulk: bulk(&m),
        category: category(&m),
        ..Default::default()
    };
    // A mail with only HTML: its text from the HTML (snippets, search).
    if p.text.trim().is_empty()
        && let Some(h) = &p.html
    {
        p.text = crate::content::text::from_html(h);
    }
    for (a, cid, inline, bytes) in parts(&m) {
        if let (Some(cid), true) = (cid, inline) {
            p.inline.push((cid, a.mime, bytes.to_vec()));
            continue;
        }
        p.attachments.push(a);
    }
    Some(p)
}

/// Each part besides the text: (what it is, its Content-ID, inline, bytes).
fn parts<'a>(m: &'a mail_parser::Message<'a>) -> Vec<(Attachment, Option<String>, bool, &'a [u8])> {
    m.attachments()
        .map(|part| {
            let mime = part
                .content_type()
                .map(|c| match c.subtype() {
                    Some(s) => format!("{}/{}", c.ctype(), s),
                    None => c.ctype().to_string(),
                })
                .unwrap_or_else(|| "application/octet-stream".into());
            let cid = part
                .content_id()
                .map(|c| c.trim_matches(['<', '>']).to_string());
            let inline = part.content_disposition().is_some_and(|d| d.is_inline())
                || (cid.is_some() && part.attachment_name().is_none());
            let a = Attachment {
                name: part.attachment_name().unwrap_or("attachment").to_string(),
                mime,
                size: part.len() as u64,
            };
            (a, cid, inline, part.contents())
        })
        .collect()
}

/// The attachments (not the inline images) with their bytes, in the order
/// `Parsed::attachments` lists them.
pub fn attachments(raw: &[u8]) -> Vec<(Attachment, Vec<u8>)> {
    let Some(m) = MessageParser::default().parse(raw) else {
        return Vec::new();
    };
    parts(&m)
        .into_iter()
        .filter(|(_, cid, inline, _)| !(cid.is_some() && *inline))
        .map(|(a, _, _, b)| (a, b.to_vec()))
        .collect()
}

/// The first `n` characters of the text on one line, quotes left out.
pub fn snippet(text: &str, n: usize) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('>') {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(l);
        if out.chars().count() >= n {
            break;
        }
    }
    out.chars().take(n).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headers_threads_and_parts() {
        let raw = b"Message-ID: <b@x>\r\nIn-Reply-To: <a@x>\r\nReferences: <r@x> <a@x>\r\n\
From: Maya Lindqvist <maya@example.org>\r\nTo: me@example.org, Other <o@example.org>\r\n\
Subject: Re: Tickets\r\nDate: Tue, 22 Dec 2026 09:42:00 +0000\r\n\r\nHello\r\n> quoted\r\nthere\r\n";
        let p = parse(raw).unwrap();
        assert_eq!(p.message_id, "b@x");
        assert_eq!(p.in_reply_to.as_deref(), Some("a@x"));
        assert_eq!(p.references, ["r@x", "a@x"]);
        assert_eq!(p.from.name, "Maya Lindqvist");
        assert_eq!(p.to.len(), 2);
        assert_eq!(p.date, 1797932520);
        assert_eq!(snippet(&p.text, 80), "Hello there");
    }

    #[test]
    fn lists_and_machines_are_bulk() {
        let head = |extra: &str, from: &str| {
            format!("Message-ID: <m@x>\r\nFrom: {from}\r\nSubject: s\r\n{extra}\r\nhi\r\n")
        };
        let bulk = |extra, from| parse(head(extra, from).as_bytes()).unwrap().bulk;
        assert!(!bulk("", "Maya <maya@example.org>"));
        assert!(bulk(
            "List-Unsubscribe: <https://x.example.org/u>\r\n",
            "News <news@example.org>"
        ));
        assert!(bulk(
            "List-Id: <club.example.org>\r\n",
            "Maya <maya@example.org>"
        ));
        assert!(bulk(
            "Auto-Submitted: auto-generated\r\n",
            "Build <ci@example.org>"
        ));
        assert!(!bulk("Auto-Submitted: no\r\n", "Maya <maya@example.org>"));
        assert!(bulk("Precedence: bulk\r\n", "Shop <shop@example.org>"));
        assert!(bulk("", "Shop <no-reply@example.org>"));
        assert!(bulk("", "Shop <noreply@example.org>"));
    }

    #[test]
    fn categories_from_the_header() {
        let cat = |extra: &str, from: &str, subject: &str| {
            let raw = format!(
                "Message-ID: <m@x>\r\nFrom: {from}\r\nSubject: {subject}\r\n{extra}\r\nhi\r\n"
            );
            parse(raw.as_bytes()).unwrap().category
        };
        let list = "List-Unsubscribe: <https://x.example.org/u>\r\n";
        assert_eq!(cat("", "maya@example.org", "Hi"), Category::Primary);
        assert_eq!(
            cat(list, "news@example.org", "Digest"),
            Category::Newsletters
        );
        assert_eq!(
            cat(
                &format!("{list}X-Mailchimp-Campaign: 1\r\n"),
                "news@example.org",
                "Digest"
            ),
            Category::Promotions
        );
        assert_eq!(
            cat("", "no-reply@shop.example.org", "Your order has shipped"),
            Category::Transactions
        );
        assert_eq!(
            cat(list, "x@facebookmail.com", "New comment"),
            Category::Social
        );
    }

    #[test]
    fn html_only_has_text() {
        let raw = b"Subject: x\r\nContent-Type: text/html\r\n\r\n<p>Hi <b>you</b></p>";
        let p = parse(raw).unwrap();
        assert!(p.html.is_some());
        assert_eq!(p.text.trim(), "Hi you");
    }

    #[test]
    fn plain_text_has_no_html() {
        let raw = b"Subject: x\r\nContent-Type: text/plain\r\n\r\nHi you";
        let p = parse(raw).unwrap();
        assert_eq!(p.html, None);
        assert_eq!(p.text.trim(), "Hi you");
    }
}
