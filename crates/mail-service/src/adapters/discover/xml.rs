//! Thunderbird's autoconfig format (ISPDB and `autoconfig.<domain>`): the
//! first IMAP and SMTP server.

use spectra_mail_core::config::{Security, Server};

fn tag<'a>(block: &'a str, name: &str) -> Option<&'a str> {
    let open = format!("<{name}>");
    let start = block.find(&open)? + open.len();
    let end = block[start..].find(&format!("</{name}>"))? + start;
    Some(block[start..end].trim())
}

/// Blocks of `<{name} type="{kind}">…</{name}>`.
fn blocks<'a>(x: &'a str, name: &str, kind: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut rest = x;
    let open = format!("<{name}");
    while let Some(i) = rest.find(&open) {
        let after = &rest[i..];
        let Some(head_end) = after.find('>') else {
            break;
        };
        let head = &after[..head_end];
        let close = format!("</{name}>");
        let Some(end) = after.find(&close) else { break };
        if head.contains(&format!("type=\"{kind}\"")) {
            out.push(&after[head_end + 1..end]);
        }
        rest = &after[end + close.len()..];
    }
    out
}

fn server(b: &str) -> Option<(Server, String)> {
    let security = match tag(b, "socketType")? {
        "SSL" => Security::Tls,
        "STARTTLS" => Security::Starttls,
        _ => return None,
    };
    Some((
        Server {
            host: tag(b, "hostname")?.to_string(),
            port: tag(b, "port")?.parse().ok()?,
            security,
        },
        tag(b, "username").unwrap_or("%EMAILADDRESS%").to_string(),
    ))
}

/// (imap, smtp, username pattern); plain-text servers are skipped.
pub fn parse(x: &str) -> Option<(Server, Server, String)> {
    let imap = blocks(x, "incomingServer", "imap")
        .into_iter()
        .find_map(server)?;
    let smtp = blocks(x, "outgoingServer", "smtp")
        .into_iter()
        .find_map(server)?;
    Some((imap.0, smtp.0, imap.1))
}
