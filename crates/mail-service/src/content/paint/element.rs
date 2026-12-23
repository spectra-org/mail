//! One element painted for litehtml (see `paint`): its colours made
//! readable (and recoloured to the theme when adapted), its fixed layout
//! widths made to shrink with the pane. The layout itself (tables,
//! padding, borders, radii, backgrounds) litehtml draws as written.

use super::{Frame, Look, attr, colour_of, images, px};
use crate::content::colour::to_hex;
use crate::content::contrast;
use crate::content::css::{self, Decls, El};
use crate::content::markup::start;
use crate::content::sanitize::HELD;

/// Fixed widths from this up are a mail's column or a wide picture: they
/// become a maximum, so a narrower pane narrows them instead of drawing
/// them scaled down.
pub(super) const WIDE: f32 = 300.0;

fn with_style(mut attrs: Vec<(String, String)>, d: &Decls) -> Vec<(String, String)> {
    if !d.is_empty() {
        attrs.push(("style".into(), css::to_style(d)));
    }
    attrs
}

/// The element's colours on what it is drawn on: (its background if it
/// paints one, its text colour). Sets `color` (and `background-color`)
/// in `d`.
fn colours(
    d: &mut Decls,
    name: &str,
    parent: &Frame,
    look: &Look,
) -> (Option<super::Rgb>, super::Rgb) {
    let is_a = name == "a";
    let mut bg = colour_of(css::get(d, "background-color"));
    let mut fg = colour_of(css::get(d, "color"));
    if let Some(t) = look.theme {
        bg = bg.map(|c| t.background(c));
        fg = fg.map(|c| t.foreground(c));
        for k in [
            "border-top-color",
            "border-right-color",
            "border-bottom-color",
            "border-left-color",
            "border-color",
        ] {
            if let Some(c) = colour_of(css::get(d, k)) {
                css::set(d, k, &to_hex(t.background(c)));
            }
        }
    }
    css::remove(d, |k| k == "background-color" || k == "color");
    let mut eff_fg = fg.unwrap_or(if is_a { look.link } else { parent.fg });
    // As designed, a text that falls short on the author's own background
    // (white on a mid blue) darkens that background a little first: closer
    // to the design than black text on blue.
    if look.theme.is_none() {
        bg = bg.map(|b| contrast::backdrop(eff_fg, b).unwrap_or(b));
    }
    let eff_bg = bg.unwrap_or(parent.bg);
    if fg.is_some() || bg.is_some() || is_a {
        eff_fg = contrast::readable(eff_fg, eff_bg);
        css::set(d, "color", &to_hex(eff_fg));
    }
    if let Some(c) = bg {
        css::set(d, "background-color", &to_hex(c));
    }
    (bg, eff_fg)
}

pub(super) fn element(
    name: &str,
    attrs: Vec<(String, String)>,
    mut d: Decls,
    el: El,
    parent: &Frame,
    look: &Look,
) -> (String, Frame) {
    let (bg, fg) = colours(&mut d, name, parent, look);
    let frame = Frame {
        name: name.to_string(),
        el,
        bg: bg.unwrap_or(parent.bg),
        fg,
        center: centres(name, &attrs, &d, parent),
        close: format!("</{name}>"),
    };
    let width = css::get(&d, "width")
        .and_then(px)
        .or_else(|| px(attr(&attrs, "width")));
    let height = css::get(&d, "height")
        .and_then(px)
        .or_else(|| px(attr(&attrs, "height")));
    // The colours are in the style now; the sheet was inlined (no class
    // or id is needed).
    let mut a: Vec<(String, String)> = attrs
        .into_iter()
        .filter(|(k, _)| !matches!(k.as_str(), "class" | "id" | "bgcolor" | "color" | "style"))
        .collect();
    if name == "img" {
        let src = attr(&a, "src");
        if src == HELD {
            return (images::held(attr(&a, "alt"), width, height), frame);
        }
        // A picture never wider than the pane; its height follows. A
        // width of any kind (a pixel size a narrow cell or the pane
        // clamps, a percentage) drops the height, so the bitmap's own
        // shape decides it: a kept height would squeeze or stretch it.
        css::set(&mut d, "max-width", "100%");
        let sized = !attr(&a, "width").trim().is_empty()
            || css::get(&d, "width").is_some_and(|w| !w.trim().is_empty());
        if sized {
            a.retain(|(k, _)| k != "height");
            css::remove(&mut d, |k| k == "height");
            css::set(&mut d, "height", "auto");
        }
    }
    if name == "table" && css::get(&d, "text-align").is_none() {
        // A table starts its text at the left again, as browsers do for
        // mail (quirks mode): an `align="center"` cell around it centres
        // the table, not every line in it.
        css::set(&mut d, "text-align", "left");
    }
    if name == "table" && (parent.center || attr(&a, "align").eq_ignore_ascii_case("center")) {
        // A browser centres a table in a centred cell (a quirk mails rely on).
        css::set(&mut d, "margin-left", "auto");
        css::set(&mut d, "margin-right", "auto");
    }
    if name != "img"
        && let Some(w) = width.filter(|w| *w >= WIDE)
    {
        match name {
            "table" | "div" | "center" | "p" | "blockquote" => {
                a.retain(|(k, _)| k != "width");
                css::set(&mut d, "width", "100%");
                css::set(&mut d, "max-width", &format!("{w}px"));
            }
            _ => {}
        }
    }
    (start(name, &with_style(a, &d)), frame)
}

/// Whether a table inside this element is centred: `align="center"` or
/// `text-align: center` here, or inherited from a centring parent.
fn centres(name: &str, attrs: &[(String, String)], d: &Decls, parent: &Frame) -> bool {
    let align = attr(attrs, "align").to_ascii_lowercase();
    let text_align = css::get(d, "text-align")
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    match (align.as_str(), text_align.as_str()) {
        ("center", _) | (_, "center") => name != "table",
        ("", "") => name == "center" || (name != "table" && parent.center),
        _ => false,
    }
}
