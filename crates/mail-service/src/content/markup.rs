//! Tags of sanitised HTML (html5ever's serialisation: every element closed,
//! attribute values double-quoted) and attributes of raw HTML.

pub enum Tok<'a> {
    Start {
        name: String,
        attrs: Vec<(String, String)>,
    },
    End(String),
    Text(&'a str),
}

pub const VOID: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

pub fn tokens(s: &str) -> Vec<Tok<'_>> {
    let mut out = Vec::new();
    let mut rest = s;
    while !rest.is_empty() {
        let Some(lt) = rest.find('<') else {
            out.push(Tok::Text(rest));
            break;
        };
        if lt > 0 {
            out.push(Tok::Text(&rest[..lt]));
        }
        let tag = &rest[lt + 1..];
        let end = tag_end(tag);
        let inner = &tag[..end];
        if let Some(name) = inner.strip_prefix('/') {
            out.push(Tok::End(name.trim().to_ascii_lowercase()));
        } else {
            let inner = inner.trim_end_matches('/');
            let n = inner.find(char::is_whitespace).unwrap_or(inner.len());
            out.push(Tok::Start {
                name: inner[..n].to_ascii_lowercase(),
                attrs: attrs(&inner[n..]),
            });
        }
        rest = &tag[(end + 1).min(tag.len())..];
    }
    out
}

/// The index of the `>` ending a tag, quotes respected.
fn tag_end(s: &str) -> usize {
    let mut quote = None;
    for (i, c) in s.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), c) if c == q => quote = None,
            (None, '>') => return i,
            _ => {}
        }
    }
    s.len()
}

/// `a="1" b='2' c=3 d`: names lower-cased, values unescaped.
pub fn attrs(s: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = s.trim_start();
    while !rest.is_empty() {
        let n = rest
            .find(|c: char| c.is_whitespace() || c == '=')
            .unwrap_or(rest.len());
        let name = rest[..n].to_ascii_lowercase();
        rest = rest[n..].trim_start();
        let mut value = String::new();
        if let Some(r) = rest.strip_prefix('=') {
            let r = r.trim_start();
            let (v, after) = match r.chars().next() {
                Some(q @ ('"' | '\'')) => {
                    let e = r[1..].find(q).map_or(r.len(), |e| e + 1);
                    (&r[1..e], &r[(e + 1).min(r.len())..])
                }
                _ => {
                    let e = r.find(char::is_whitespace).unwrap_or(r.len());
                    (&r[..e], &r[e..])
                }
            };
            value = unescape(v);
            rest = after.trim_start();
        }
        if !name.is_empty() && name != "/" {
            out.push((name, value));
        }
    }
    out
}

fn unescape(v: &str) -> String {
    v.replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", "\u{a0}")
        .replace("&amp;", "&")
}

pub fn escape(v: &str) -> String {
    v.replace('&', "&amp;").replace('"', "&quot;")
}

pub fn start(name: &str, attrs: &[(String, String)]) -> String {
    let mut s = format!("<{name}");
    for (k, v) in attrs {
        s.push_str(&format!(" {k}=\"{}\"", escape(v)));
    }
    s.push('>');
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_and_attributes() {
        let t = tokens(r#"<p class="a b" title="x > y">Hi &amp; bye<br></p>"#);
        assert!(
            matches!(&t[0], Tok::Start { name, attrs } if name == "p" && attrs[1].1 == "x > y")
        );
        assert!(matches!(&t[1], Tok::Text("Hi &amp; bye")));
        assert!(matches!(&t[3], Tok::End(n) if n == "p"));
        let a = attrs(" bgcolor=#fff style='color: red' nowrap");
        assert_eq!(a[0], ("bgcolor".into(), "#fff".into()));
        assert_eq!(a[1].1, "color: red");
        assert_eq!(a[2].0, "nowrap");
    }
}
