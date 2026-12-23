//! Safe HTML (M9): no scripts, forms, frames, event handlers or `<meta>`;
//! `cid:` images inlined; every remote URL in images and styles held back
//! unless the sender is allowed; links kept (they open only on a click).

use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use base64::Engine;

const TAGS: &[&str] = &[
    "a",
    "abbr",
    "b",
    "big",
    "blockquote",
    "br",
    "center",
    "code",
    "div",
    "em",
    "font",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "hr",
    "i",
    "img",
    "li",
    "ol",
    "p",
    "pre",
    "s",
    "small",
    "span",
    "strong",
    "sub",
    "sup",
    "table",
    "tbody",
    "td",
    "tfoot",
    "th",
    "thead",
    "tr",
    "u",
    "ul",
];
const ATTRS: &[&str] = &[
    "style",
    "bgcolor",
    "color",
    "align",
    "valign",
    "width",
    "height",
    "border",
    "cellpadding",
    "cellspacing",
    "alt",
    "title",
    "face",
    "size",
    "colspan",
    "rowspan",
    // For the painter, which inlines the mail's `<style>` rules and drops them.
    "class",
    "id",
];

pub struct Safe {
    pub html: String,
    /// Remote images and style URLs held back.
    pub blocked: u32,
}

type Filter = Box<dyn for<'u> Fn(&str, &str, &'u str) -> Option<Cow<'u, str>> + Send + Sync>;

/// A transparent 1×1 GIF: what a held-back image shows.
pub const HELD: &str =
    "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7";

fn filter(cids: Vec<(String, String)>, remote: bool, blocked: Arc<AtomicU32>) -> Filter {
    Box::new(move |el: &str, attr: &str, v: &str| match attr {
        "src" if el == "img" => {
            if let Some(id) = v.strip_prefix("cid:") {
                let found = cids
                    .iter()
                    .find(|(c, _)| c == id)
                    .map(|(_, d)| Cow::Owned(d.clone()));
                if found.is_none() {
                    blocked.fetch_add(1, Ordering::Relaxed);
                }
                return found;
            }
            if v.starts_with("data:image/") || (remote && v.starts_with("https://")) {
                return Some(Cow::Owned(v.to_string()));
            }
            blocked.fetch_add(1, Ordering::Relaxed);
            // An empty pixel keeps its place (no src: Qt would load the
            // window's own file as the image).
            Some(Cow::Borrowed(HELD))
        }
        "style" => {
            let (s, held) = style(v);
            blocked.fetch_add(held, Ordering::Relaxed);
            Some(Cow::Owned(s))
        }
        _ => Some(Cow::Borrowed(v)),
    })
}

/// `inline`: (content id, mime, bytes).
pub fn sanitize(html: &str, inline: &[(String, String, Vec<u8>)], remote: bool) -> Safe {
    let blocked = Arc::new(AtomicU32::new(0));
    let cids: Vec<(String, String)> = inline
        .iter()
        .map(|(id, mime, b)| {
            (
                id.clone(),
                format!(
                    "data:{mime};base64,{}",
                    base64::engine::general_purpose::STANDARD.encode(b)
                ),
            )
        })
        .collect();
    let tags: HashSet<&str> = TAGS.iter().copied().collect();
    let generic: HashSet<&str> = ATTRS.iter().copied().collect();
    let clean = ammonia::Builder::default()
        .tags(tags)
        .generic_attributes(generic)
        .add_tag_attributes("a", ["href"])
        .add_tag_attributes("img", ["src"])
        .url_schemes(
            ["http", "https", "mailto", "data", "cid"]
                .into_iter()
                .collect(),
        )
        .link_rel(Some("noopener noreferrer"))
        .attribute_filter(filter(cids, remote, blocked.clone()))
        .clean(html)
        .to_string();
    Safe {
        html: clean,
        blocked: blocked.load(Ordering::Relaxed),
    }
}

/// A style attribute without behaviours or positioning, and with no URL but
/// a `data:` picture: a remote background picture is held back (dropped,
/// counted). Returns the style and how many were held back.
fn style(v: &str) -> (String, u32) {
    let mut d = super::css::parse(v);
    super::css::remove(&mut d, |k| {
        matches!(k, "position" | "behavior" | "-moz-binding")
    });
    let before = d.len();
    d.retain(|(_, v)| {
        let url = v
            .find("url(")
            .map(|i| v[i + 4..].trim_start_matches(['"', '\'']));
        !v.contains("expression(") && url.is_none_or(|u| u.starts_with("data:image/"))
    });
    let held = (before - d.len()) as u32;
    (super::css::to_style(&d), held)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scripts_go_remote_content_waits() {
        let h = r#"<p onclick="x()">Hi<script>alert(1)</script></p><img src="https://t.example/p.gif"><img src="cid:logo">
<div style="background: url(https://t.example/bg.png); color: #222222">x</div><a href="https://example.org">l</a><iframe src="https://e.example"></iframe><form><input></form>"#;
        let s = sanitize(
            h,
            &[("logo".into(), "image/png".into(), vec![1, 2, 3])],
            false,
        );
        assert!(
            !s.html.contains("script")
                && !s.html.contains("onclick")
                && !s.html.contains("iframe")
                && !s.html.contains("input")
        );
        assert!(!s.html.contains("t.example"), "{}", s.html);
        assert!(s.html.contains("data:image/png;base64,AQID"));
        assert!(s.html.contains("href=\"https://example.org\""));
        assert_eq!(s.blocked, 2, "the remote picture and the remote background");
        let allowed = sanitize(h, &[], true);
        assert!(allowed.html.contains("https://t.example/p.gif"));
        assert_eq!(
            allowed.blocked, 2,
            "the cid without its part, the background"
        );
    }
}
