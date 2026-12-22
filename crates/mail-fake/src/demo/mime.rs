//! Raw messages for the demo: plain, HTML (with its plain part) and
//! attachments, as a mail client would send them.

use base64::Engine;

use crate::seed::rfc2822;

pub type Who = (&'static str, &'static str);

pub enum Body {
    Text(String),
    /// The plain part and the HTML part (multipart/alternative).
    Html(String, String),
    /// A plain text and a file (name, mime type, bytes).
    File(String, &'static str, &'static str, Vec<u8>),
}

pub struct Mail {
    pub id: String,
    pub from: Who,
    pub to: Vec<Who>,
    pub cc: Vec<Who>,
    pub subject: String,
    pub date: i64,
    /// The thread so far, oldest first (References; the last is In-Reply-To).
    pub refs: Vec<String>,
    pub body: Body,
    /// A list's or a shop's mail: `List-Unsubscribe`.
    pub bulk: bool,
}

fn list(v: &[Who]) -> String {
    v.iter()
        .map(|(n, a)| format!("{n} <{a}>"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn b64(bytes: &[u8]) -> String {
    let s = base64::engine::general_purpose::STANDARD.encode(bytes);
    s.as_bytes()
        .chunks(76)
        .map(|c| String::from_utf8_lossy(c).into_owned())
        .collect::<Vec<_>>()
        .join("\r\n")
}

impl Mail {
    pub fn raw(&self) -> Vec<u8> {
        let mut h = format!(
            "Message-ID: <{}>\r\nFrom: {} <{}>\r\nTo: {}\r\nSubject: {}\r\nDate: {}\r\nMIME-Version: 1.0\r\n",
            self.id,
            self.from.0,
            self.from.1,
            list(&self.to),
            self.subject,
            rfc2822(self.date)
        );
        if self.bulk {
            h.push_str(&format!(
                "List-Unsubscribe: <https://{}/unsubscribe>\r\n",
                self.from.1.split('@').nth(1).unwrap_or("example.org")
            ));
        }
        if !self.cc.is_empty() {
            h.push_str(&format!("Cc: {}\r\n", list(&self.cc)));
        }
        if let Some(last) = self.refs.last() {
            let refs: Vec<String> = self.refs.iter().map(|r| format!("<{r}>")).collect();
            h.push_str(&format!(
                "In-Reply-To: <{last}>\r\nReferences: {}\r\n",
                refs.join(" ")
            ));
        }
        let b = format!("b-{}", self.id.replace(['@', '.'], "-"));
        let body = match &self.body {
            Body::Text(t) => format!("Content-Type: text/plain; charset=utf-8\r\n\r\n{t}\r\n"),
            Body::Html(t, html) => format!(
                "Content-Type: multipart/alternative; boundary=\"{b}\"\r\n\r\n--{b}\r\n\
Content-Type: text/plain; charset=utf-8\r\n\r\n{t}\r\n--{b}\r\n\
Content-Type: text/html; charset=utf-8\r\n\r\n{html}\r\n--{b}--\r\n"
            ),
            Body::File(t, name, mime, bytes) => format!(
                "Content-Type: multipart/mixed; boundary=\"{b}\"\r\n\r\n--{b}\r\n\
Content-Type: text/plain; charset=utf-8\r\n\r\n{t}\r\n--{b}\r\n\
Content-Type: {mime}; name=\"{name}\"\r\nContent-Disposition: attachment; filename=\"{name}\"\r\n\
Content-Transfer-Encoding: base64\r\n\r\n{}\r\n--{b}--\r\n",
                b64(bytes)
            ),
        };
        format!("{h}{body}").into_bytes()
    }
}

/// A tiny PNG (one pixel) and a one-page PDF-like file: enough for a chip.
pub fn png() -> Vec<u8> {
    base64::engine::general_purpose::STANDARD
        .decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==")
        .unwrap_or_default()
}

pub fn pdf(title: &str) -> Vec<u8> {
    format!("%PDF-1.4\n% {title}\n1 0 obj << /Type /Catalog >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF\n")
        .into_bytes()
}
