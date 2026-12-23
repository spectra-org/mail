//! The painter (M14, M15): sanitised HTML made ready for the window's
//! litehtml view. The mail's `<style>` rules are inlined (litehtml would
//! read them, but the colours must be checked per element); fixed widths
//! become maxima so a narrow pane narrows the layout; small held-back
//! pictures vanish, larger ones leave their alt text (`images`); hidden
//! preheaders go. Every element that sets a colour or a background, and
//! every link, gets a text colour that reads on the background it is
//! drawn on (`contrast::MIN`).

mod columns;
mod element;
mod images;

use super::adapt::Theme;
use super::colour::{Rgb, oklch, parse};
use super::css::{self, Decls, El, Sheet};
use super::markup::{self, Tok, VOID};

/// How a mail is painted: recoloured to `theme` (a plain mail) or as
/// designed (`theme` None), on `bg` with `fg` as its default text.
pub struct Look {
    pub theme: Option<Theme>,
    pub bg: Rgb,
    pub fg: Rgb,
    pub link: Rgb,
}

pub(super) struct Frame {
    name: String,
    el: El,
    bg: Rgb,
    fg: Rgb,
    /// Tables inside are centred (`align="center"` around them).
    center: bool,
    close: String,
}

pub(super) fn attr<'a>(attrs: &'a [(String, String)], k: &str) -> &'a str {
    attrs
        .iter()
        .find(|(n, _)| n == k)
        .map_or("", |(_, v)| v.as_str())
}

/// A colour that paints: `transparent` and see-through `rgba` are none.
pub(super) fn colour_of(v: Option<&str>) -> Option<Rgb> {
    let v = v?.trim();
    if v.eq_ignore_ascii_case("transparent") {
        return None;
    }
    if let Some(inner) = v.strip_prefix("rgba(") {
        let alpha = inner.trim_end_matches(')').split([',', '/']).nth(3);
        if alpha
            .and_then(|a| a.trim().parse::<f32>().ok())
            .is_some_and(|a| a < 0.1)
        {
            return None;
        }
    }
    parse(v)
}

pub(super) fn px(v: &str) -> Option<f32> {
    let v = v.trim();
    if v.ends_with('%') {
        return None;
    }
    v.trim_end_matches("px").trim().parse().ok()
}

pub(super) fn near_white(c: Rgb) -> bool {
    oklch(c).0 > 0.97
}

fn el_of(name: &str, attrs: &[(String, String)]) -> El {
    El {
        tag: name.to_string(),
        classes: attr(attrs, "class")
            .split_whitespace()
            .map(String::from)
            .collect(),
        id: attr(attrs, "id").to_string(),
    }
}

/// Presentational attributes, then the sheet's rules, then the style.
fn decls_of(sheet: &Sheet, ancestors: &[&El], el: &El, attrs: &[(String, String)]) -> Decls {
    let mut d = Decls::new();
    let bgcolor = attr(attrs, "bgcolor");
    if !bgcolor.is_empty() {
        css::set(&mut d, "background-color", bgcolor);
    }
    if el.tag == "font" && !attr(attrs, "color").is_empty() {
        css::set(&mut d, "color", attr(attrs, "color"));
    }
    for (k, v) in sheet
        .decls(ancestors, el)
        .into_iter()
        .chain(css::parse(attr(attrs, "style")))
    {
        css::set(&mut d, &k, &v);
    }
    d
}

fn hidden(d: &Decls) -> bool {
    css::get(d, "display").is_some_and(|v| v.trim() == "none")
        || css::get(d, "max-height").and_then(px) == Some(0.0)
        || css::get(d, "mso-hide").is_some_and(|v| v.trim() == "all")
}

/// The declarations of a `<body>` (raw HTML) with the sheet's rules for
/// `html` and `body`: where a mail sets its paper and its ink.
pub fn body_decls(html: &str, sheet: &Sheet) -> Decls {
    let mut d = Decls::new();
    for tag in ["html", "body"] {
        let lower = html.to_ascii_lowercase();
        let attrs = lower
            .find(&format!("<{tag}"))
            .filter(|i| lower[i + tag.len() + 1..].starts_with([' ', '>', '\t', '\n', '\r']))
            .map(|i| {
                let rest = &html[i + tag.len() + 1..];
                markup::attrs(&rest[..rest.find('>').unwrap_or(rest.len())])
            })
            .unwrap_or_default();
        let el = el_of(tag, &attrs);
        for (k, v) in decls_of(sheet, &[], &el, &attrs) {
            css::set(&mut d, &k, &v);
        }
    }
    d
}

/// A mail that paints its own backgrounds (anything but white): it is
/// shown as designed, on its paper.
pub fn designed(html: &str, sheet: &Sheet, body: &Decls) -> bool {
    let paints = |d: &Decls| {
        colour_of(css::get(d, "background-color")).is_some_and(|c| !near_white(c))
            || css::get(d, "background-image").is_some()
    };
    if paints(body) {
        return true;
    }
    let mut stack: Vec<El> = Vec::new();
    for t in markup::tokens(html) {
        match t {
            Tok::Start { name, attrs } => {
                let el = el_of(&name, &attrs);
                let ancestors: Vec<&El> = stack.iter().collect();
                if paints(&decls_of(sheet, &ancestors, &el, &attrs)) {
                    return true;
                }
                if !VOID.contains(&name.as_str()) {
                    stack.push(el);
                }
            }
            Tok::End(_) => {
                stack.pop();
            }
            Tok::Text(_) => {}
        }
    }
    false
}

pub fn paint(html: &str, sheet: &Sheet, look: &Look) -> String {
    let mut out = String::with_capacity(html.len() + html.len() / 4);
    let mut stack = vec![Frame {
        name: String::new(),
        el: El::default(),
        bg: look.bg,
        fg: look.fg,
        center: false,
        close: String::new(),
    }];
    let tokens = markup::tokens(html);
    let cells = columns::cells(&tokens);
    // Depth inside a hidden element.
    let mut skip = 0usize;
    for (i, t) in tokens.into_iter().enumerate() {
        match t {
            Tok::Text(s) if skip == 0 => out.push_str(s),
            Tok::Text(_) => {}
            Tok::End(n) => {
                if skip > 0 {
                    skip -= usize::from(!VOID.contains(&n.as_str()));
                } else if stack.len() > 1 && stack.last().is_some_and(|f| f.name == n) {
                    out.push_str(&stack.pop().map(|f| f.close).unwrap_or_default());
                }
            }
            Tok::Start { name, attrs } => {
                let void = VOID.contains(&name.as_str());
                if skip > 0 {
                    skip += usize::from(!void);
                    continue;
                }
                let el = el_of(&name, &attrs);
                let ancestors: Vec<&El> = stack[1..].iter().map(|f| &f.el).collect();
                let mut d = decls_of(sheet, &ancestors, &el, &attrs);
                let cell = cells.get(&i);
                let mut attrs = attrs;
                if let Some(c) = cell {
                    attrs.retain(|(k, _)| k != "width");
                    css::set(
                        &mut d,
                        "width",
                        match c {
                            columns::Cell::Column(_) => "100%",
                            columns::Cell::Share(s) => s,
                        },
                    );
                }
                if hidden(&d) {
                    skip = usize::from(!void);
                    continue;
                }
                let parent = stack.last().expect("the root frame");
                let (html, mut frame) = element::element(&name, attrs, d, el, parent, look);
                out.push_str(&html);
                if let Some(columns::Cell::Column(w)) = cell {
                    out.push_str(&format!(
                        "<div style=\"max-width: {w}px; margin-left: auto; margin-right: auto\">"
                    ));
                    frame.close.insert_str(0, "</div>");
                }
                if !void {
                    stack.push(frame);
                }
            }
        }
    }
    while stack.len() > 1 {
        out.push_str(&stack.pop().map(|f| f.close).unwrap_or_default());
    }
    out
}

/// Every text run whose colour reads below `contrast::MIN` on the
/// background Qt draws it on: (text, ratio). Qt's rules: a colour and a
/// background inherit; a link without a colour is Qt's blue.
#[cfg(test)]
pub fn audit(html: &str, bg: Rgb, fg: Rgb) -> Vec<(String, f32)> {
    use super::contrast::{MIN, ratio};
    let mut stack = vec![(bg, fg)];
    let mut bad = Vec::new();
    for t in markup::tokens(html) {
        match t {
            Tok::Start { name, attrs } => {
                let (pbg, pfg) = *stack.last().unwrap();
                let d = css::parse(attr(&attrs, "style"));
                let b = colour_of(css::get(&d, "background-color"))
                    .or_else(|| colour_of(Some(attr(&attrs, "bgcolor"))))
                    .unwrap_or(pbg);
                let link = (name == "a").then(|| parse("#0000ee").unwrap());
                let f = colour_of(css::get(&d, "color")).or(link).unwrap_or(pfg);
                if !VOID.contains(&name.as_str()) {
                    stack.push((b, f));
                }
            }
            Tok::End(_) => {
                if stack.len() > 1 {
                    stack.pop();
                }
            }
            Tok::Text(s) => {
                let (b, f) = *stack.last().unwrap();
                let r = ratio(f, b);
                if !s.trim().is_empty() && s.trim() != "&nbsp;" && r < MIN {
                    bad.push((s.trim().to_string(), r));
                }
            }
        }
    }
    bad
}
