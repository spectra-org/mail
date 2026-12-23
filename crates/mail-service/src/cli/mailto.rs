//! A `mailto:` URL (RFC 6068) as a new mail: what the desktop's mail handler
//! (`spectra-mail app open %u`) and `compose mailto:…` get.

/// The new mail a `mailto:` URL asks for.
#[derive(Debug, Default, PartialEq)]
pub struct Mailto {
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    pub subject: String,
    pub body: String,
}

/// Parses `mailto:…`; `None` for anything else. Unknown header fields are
/// left out; `+` stays a plus (RFC 6068 has no form encoding).
pub fn parse(url: &str) -> Option<Mailto> {
    let rest = url
        .get(..7)
        .filter(|s| s.eq_ignore_ascii_case("mailto:"))
        .map(|_| &url[7..])?;
    let (addrs, query) = rest.split_once('?').unwrap_or((rest, ""));
    let mut m = Mailto::default();
    push_addresses(&mut m.to, &decode(addrs));
    for field in query.split('&').filter(|f| !f.is_empty()) {
        let (name, value) = field.split_once('=').unwrap_or((field, ""));
        let value = decode(value);
        match decode(name).to_ascii_lowercase().as_str() {
            "to" => push_addresses(&mut m.to, &value),
            "cc" => push_addresses(&mut m.cc, &value),
            "bcc" => push_addresses(&mut m.bcc, &value),
            "subject" => m.subject = value,
            "body" => m.body = value.replace("\r\n", "\n"),
            _ => {}
        }
    }
    Some(m)
}

fn push_addresses(into: &mut Vec<String>, list: &str) {
    into.extend(
        list.split(',')
            .map(str::trim)
            .filter(|a| !a.is_empty())
            .map(String::from),
    );
}

/// Percent-decoding as UTF-8; a broken `%` sequence stays as it is.
fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        match (
            b[i],
            b.get(i + 1).and_then(|&c| hex(c)),
            b.get(i + 2).and_then(|&c| hex(c)),
        ) {
            (b'%', Some(h), Some(l)) => {
                out.push((h * 16 + l) as u8);
                i += 3;
            }
            (c, _, _) => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_address() {
        let m = parse("mailto:ana@x.example").unwrap();
        assert_eq!(m.to, vec!["ana@x.example"]);
        assert_eq!(
            m,
            Mailto {
                to: m.to.clone(),
                ..Default::default()
            }
        );
    }

    #[test]
    fn every_field_percent_decoded() {
        let m = parse(
            "MAILTO:a@x.example,b@x.example?cc=c@x.example&BCC=d%40x.example%2C%20e@x.example\
             &subject=Gr%C3%BC%C3%9Fe%20%26%20more&body=line%201%0D%0Aline+2&in-reply-to=%3Cid%3E",
        )
        .unwrap();
        assert_eq!(m.to, vec!["a@x.example", "b@x.example"]);
        assert_eq!(m.cc, vec!["c@x.example"]);
        assert_eq!(m.bcc, vec!["d@x.example", "e@x.example"]);
        assert_eq!(m.subject, "Grüße & more");
        assert_eq!(m.body, "line 1\nline+2");
    }

    #[test]
    fn to_fields_add_up_and_no_address_is_fine() {
        let m = parse("mailto:?to=a@x.example&to=b@x.example&subject=hi").unwrap();
        assert_eq!(m.to, vec!["a@x.example", "b@x.example"]);
        assert_eq!(m.subject, "hi");
        assert_eq!(parse("mailto:").unwrap(), Mailto::default());
    }

    #[test]
    fn broken_escapes_stay_and_other_urls_are_not_mail() {
        assert_eq!(parse("mailto:?subject=100%").unwrap().subject, "100%");
        assert_eq!(parse("mailto:?subject=%zz%4").unwrap().subject, "%zz%4");
        assert_eq!(parse("https://x.example"), None);
        assert_eq!(parse("mail"), None);
    }
}
