//! What Bridge's IMAP layer (Gluon) does with an APPEND it can't take: it
//! answers NO and keeps the message in its local-only "Recovered
//! Messages" box. Gluon refuses a To/Cc/Bcc address without an `@`.

/// The name Gluon gives its recovery box.
pub const RECOVERED: &str = "Recovered Messages";

/// The first To/Cc/Bcc address that is not one, Gluon's way.
pub fn bad_address(raw: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(raw);
    let head = text.split("\r\n\r\n").next().unwrap_or("");
    let mut fields: Vec<String> = Vec::new();
    for line in head.split("\r\n") {
        if line.starts_with([' ', '\t']) {
            if let Some(last) = fields.last_mut() {
                last.push_str(line);
            }
        } else {
            fields.push(line.to_string());
        }
    }
    for f in fields {
        let Some((name, value)) = f.split_once(':') else {
            continue;
        };
        if !["to", "cc", "bcc"].contains(&name.trim().to_ascii_lowercase().as_str()) {
            continue;
        }
        for one in value.split(',') {
            let one = one.trim();
            let addr = match (one.rfind('<'), one.rfind('>')) {
                (Some(a), Some(b)) if a < b => &one[a + 1..b],
                _ => one,
            };
            if !one.is_empty() && !addr.contains('@') {
                return Some(addr.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_an_address_without_at() {
        let ok = b"From: a@x\r\nTo: \"Ana\" <ana@x.example>, b@y\r\n\r\nhi";
        assert_eq!(bad_address(ok), None);
        let bad = b"From: a@x\r\nTo: ana@x.example,\r\n mayab\r\n\r\nhi";
        assert_eq!(bad_address(bad).as_deref(), Some("mayab"));
    }
}
