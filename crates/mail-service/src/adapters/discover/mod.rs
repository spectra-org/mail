//! Add account's autodetect (M4): the known providers, then Thunderbird's
//! ISPDB (a setting; only the domain is sent), the domain's own autoconfig
//! file, RFC 6186 SRV records, then a guess. Says what is still needed.

mod dns;
mod known;
pub mod lookup;
mod xml;

use spectra_mail_core::config::{Security, Server};
use spectra_mail_core::model::Found;

use crate::ports::discover::Lookup;

fn split(address: &str) -> Option<(&str, String)> {
    let (local, domain) = address.trim().rsplit_once('@')?;
    (!local.is_empty() && domain.contains('.')).then(|| (local, domain.to_ascii_lowercase()))
}

pub async fn discover(address: &str, lookup: &dyn Lookup, ispdb: bool) -> Option<Found> {
    let (local, domain) = split(address)?;
    if let Some(f) = known::find(&domain, address) {
        return Some(f);
    }
    let from_xml = |x: String, source: &str| {
        xml::parse(&x).map(|(imap, smtp, user)| Found {
            kind: "imap".into(),
            source: source.into(),
            imap: Some(imap),
            smtp: Some(smtp),
            username: user
                .replace("%EMAILADDRESS%", address)
                .replace("%EMAILLOCALPART%", local),
            needs: vec!["password".into()],
            ..Default::default()
        })
    };
    if ispdb
        && let Some(f) = lookup
            .ispdb(&domain)
            .await
            .and_then(|x| from_xml(x, "ispdb"))
    {
        return Some(f);
    }
    if let Some(f) = lookup
        .autoconfig(&domain)
        .await
        .and_then(|x| from_xml(x, "autoconfig"))
    {
        return Some(f);
    }
    let first = |v: Vec<(String, u16)>, security| {
        v.into_iter().next().map(|(host, port)| Server {
            host,
            port,
            security,
        })
    };
    let imap = match first(
        lookup.srv(&format!("_imaps._tcp.{domain}")).await,
        Security::Tls,
    ) {
        Some(s) => Some(s),
        None => first(
            lookup.srv(&format!("_imap._tcp.{domain}")).await,
            Security::Starttls,
        ),
    };
    let smtp = match first(
        lookup.srv(&format!("_submissions._tcp.{domain}")).await,
        Security::Tls,
    ) {
        Some(s) => Some(s),
        None => first(
            lookup.srv(&format!("_submission._tcp.{domain}")).await,
            Security::Starttls,
        ),
    };
    if let (Some(imap), Some(smtp)) = (&imap, &smtp) {
        return Some(Found {
            kind: "imap".into(),
            source: "srv".into(),
            imap: Some(imap.clone()),
            smtp: Some(smtp.clone()),
            username: address.into(),
            needs: vec!["password".into()],
            ..Default::default()
        });
    }
    Some(Found {
        kind: "imap".into(),
        source: "guess".into(),
        imap: Some(Server {
            host: format!("imap.{domain}"),
            port: 993,
            security: Security::Tls,
        }),
        smtp: Some(Server {
            host: format!("smtp.{domain}"),
            port: 465,
            security: Security::Tls,
        }),
        username: address.into(),
        needs: vec!["password".into(), "servers".into()],
        note: "Nothing told us this provider's servers: check them.".into(),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests;
