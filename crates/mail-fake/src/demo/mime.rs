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

/// A small picture (a dusk sky over water, 240 x 160, stored uncompressed)
/// for the photo mail, and a PDF-like file for the plan.
pub fn png() -> Vec<u8> {
    let (w, h) = (240u32, 160u32);
    let mut raw = Vec::new();
    for y in 0..h {
        raw.push(0);
        for x in 0..w {
            let t = y as f32 / h as f32;
            let px = if y < h * 3 / 5 {
                [
                    (40.0 + 200.0 * t) as u8,
                    (50.0 + 90.0 * t) as u8,
                    (110.0 - 30.0 * t) as u8,
                ]
            } else {
                let wave = ((x as f32 / 9.0 + y as f32).sin() * 12.0) as i32;
                [
                    (30 + wave).clamp(0, 255) as u8,
                    (60 + wave).clamp(0, 255) as u8,
                    (95 + wave).clamp(0, 255) as u8,
                ]
            };
            raw.extend_from_slice(&px);
        }
    }
    // zlib with stored blocks: no compressor needed.
    let mut z = vec![0x78, 0x01];
    let chunks: Vec<_> = raw.chunks(65535).collect();
    for (i, c) in chunks.iter().enumerate() {
        z.push(u8::from(i + 1 == chunks.len()));
        let n = c.len() as u16;
        z.extend_from_slice(&n.to_le_bytes());
        z.extend_from_slice(&(!n).to_le_bytes());
        z.extend_from_slice(c);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &v in &raw {
        a = (a + v as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    for (kind, data) in [(b"IHDR", ihdr), (b"IDAT", z), (b"IEND", Vec::new())] {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend_from_slice(&data);
        out.extend_from_slice(&body);
        out.extend_from_slice(&crc32(&body).to_be_bytes());
    }
    out
}

fn crc32(data: &[u8]) -> u32 {
    let mut c = !0u32;
    for &v in data {
        c ^= v as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
    }
    !c
}

pub fn pdf(title: &str) -> Vec<u8> {
    format!("%PDF-1.4\n% {title}\n1 0 obj << /Type /Catalog >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF\n")
        .into_bytes()
}
