//! Providers whose settings we know without asking anyone.

use spectra_mail_core::config::{Security, Server};
use spectra_mail_core::model::Found;

const PROTON: [&str; 4] = ["proton.me", "protonmail.com", "protonmail.ch", "pm.me"];

/// (domains, name, imap, smtp, note)
type Known = (
    &'static [&'static str],
    &'static str,
    (&'static str, u16, Security),
    (&'static str, u16, Security),
    &'static str,
);

const KNOWN: [Known; 6] = [
    (
        &["gmail.com", "googlemail.com"],
        "Gmail",
        ("imap.gmail.com", 993, Security::Tls),
        ("smtp.gmail.com", 465, Security::Tls),
        "Gmail needs an app password (Google account, Security, App passwords) until Gmail's own sign-in comes.",
    ),
    (
        &["outlook.com", "hotmail.com", "live.com", "msn.com"],
        "Outlook.com",
        ("outlook.office365.com", 993, Security::Tls),
        ("smtp-mail.outlook.com", 587, Security::Starttls),
        "Microsoft allows only its own sign-in (OAuth2), which Mail can't do yet.",
    ),
    (
        &["fastmail.com", "fastmail.fm"],
        "Fastmail",
        ("imap.fastmail.com", 993, Security::Tls),
        ("smtp.fastmail.com", 465, Security::Tls),
        "Fastmail needs an app password (Settings, Privacy & Security).",
    ),
    (
        &["icloud.com", "me.com", "mac.com"],
        "iCloud",
        ("imap.mail.me.com", 993, Security::Tls),
        ("smtp.mail.me.com", 587, Security::Starttls),
        "iCloud needs an app-specific password.",
    ),
    (
        &["posteo.de", "posteo.net"],
        "Posteo",
        ("posteo.de", 993, Security::Tls),
        ("posteo.de", 465, Security::Tls),
        "",
    ),
    (
        &["mailbox.org"],
        "mailbox.org",
        ("imap.mailbox.org", 993, Security::Tls),
        ("smtp.mailbox.org", 465, Security::Tls),
        "",
    ),
];

pub fn find(domain: &str, address: &str) -> Option<Found> {
    if PROTON.contains(&domain) {
        return Some(Found {
            kind: "proton".into(),
            source: "known".into(),
            provider: "Proton Mail".into(),
            username: address.into(),
            needs: vec!["bridge_password".into()],
            note: "Through Proton Mail Bridge on this computer (a paid Proton plan): sign in with your Proton address and password; Mail keeps only what Bridge gives it.".into(),
            ..Default::default()
        });
    }
    let (_, name, i, s, note) = KNOWN.iter().find(|k| k.0.contains(&domain))?;
    let server = |(h, p, sec): (&str, u16, Security)| Server {
        host: h.into(),
        port: p,
        security: sec,
    };
    Some(Found {
        kind: "imap".into(),
        source: "known".into(),
        provider: (*name).into(),
        imap: Some(server(*i)),
        smtp: Some(server(*s)),
        username: address.into(),
        needs: vec!["password".into()],
        note: (*note).into(),
    })
}
