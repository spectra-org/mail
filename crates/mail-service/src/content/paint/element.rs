//! One element painted for Qt's rich text (see `paint`): its colours made
//! readable, its box rebuilt where Qt would draw it wrong.
//! Qt facts (probed, Qt 6 via Quickshell 0.3): a table's background fills
//! the table, its cells' padding included; a cell's or a block's
//! background covers only its content, never its padding; an inline
//! background is a text highlight (no padding, no radius); cell borders,
//! `border-radius` and percentage image widths are not drawn; the
//! `padding` shorthand with several values is not read.

use super::boxes::{SIDES, border_colour, border_width, drop_box, has_padding, padding};
use super::layout::{COLUMN_END, WIDE, column_start};
use super::{Frame, Look, attr, colour_of, images, px};
use crate::content::colour::to_hex;
use crate::content::contrast;
use crate::content::css::{self, Decls, El};
use crate::content::markup::{escape, start};
use crate::content::sanitize::HELD;

/// Cell widths below this stay fixed: icon, avatar and count columns.
const NARROW: f32 = 120.0;

fn with_style(mut attrs: Vec<(String, String)>, d: &Decls) -> Vec<(String, String)> {
    if !d.is_empty() {
        attrs.push(("style".into(), css::to_style(d)));
    }
    attrs
}

pub(super) fn element(
    name: &str,
    attrs: Vec<(String, String)>,
    mut d: Decls,
    el: El,
    parent: &Frame,
    look: &Look,
) -> (String, Frame) {
    let css_height = css::get(&d, "height").and_then(px);
    let auto_margins = css::get(&d, "margin-left").is_some_and(|v| v.trim() == "auto");
    // Fonts are the window's (a mail's fonts are rarely installed: a serif
    // fallback); positioning and shadows Qt cannot draw; line heights Qt
    // applies to the line, not the box (text spills over backgrounds).
    css::remove(&mut d, |k| {
        matches!(
            k,
            "font-family"
                | "position"
                | "float"
                | "display"
                | "max-width"
                | "min-width"
                | "border-radius"
                | "box-shadow"
                | "background-image"
                | "overflow"
                | "height"
                | "min-height"
                | "line-height"
        ) || k.starts_with("mso-")
            || k.starts_with("-webkit")
    });
    // Unbreakable lines push a narrow pane wider than the window.
    if css::get(&d, "white-space").is_some_and(|v| v.trim() == "nowrap") {
        css::remove(&mut d, |k| k == "white-space");
    }
    let is_a = name == "a";
    let mut bg = colour_of(css::get(&d, "background-color"));
    let mut fg = colour_of(css::get(&d, "color"));
    if let Some(t) = look.theme {
        bg = bg.map(|c| t.background(c));
        fg = fg.map(|c| t.foreground(c));
    }
    css::remove(&mut d, |k| k == "background-color" || k == "color");
    let mut eff_fg = fg.unwrap_or(if is_a { look.link } else { parent.fg });
    // As designed, a text that falls short on the author's own background
    // (white on a mid blue) darkens that background a little first: closer
    // to the design than black text on blue.
    if look.theme.is_none() {
        bg = bg.map(|b| contrast::backdrop(eff_fg, b).unwrap_or(b));
    }
    // A background the same as the one around adds nothing (and would make
    // a link a button).
    if bg.is_some_and(|b| to_hex(b) == to_hex(parent.bg)) {
        bg = None;
    }
    let eff_bg = bg.unwrap_or(parent.bg);
    if fg.is_some() || bg.is_some() || is_a {
        eff_fg = contrast::readable(eff_fg, eff_bg);
        css::set(&mut d, "color", &to_hex(eff_fg));
    }
    let align = attr(&attrs, "align").to_ascii_lowercase();
    let text_align = css::get(&d, "text-align").unwrap_or("").trim().to_string();
    let center = text_align == "center"
        || name == "center"
        || (name != "table"
            && (align == "center" || (parent.center && align.is_empty() && text_align.is_empty())));
    let mut frame = Frame {
        name: name.to_string(),
        el,
        bg: eff_bg,
        fg: eff_fg,
        center,
        fixed: parent.fixed,
        cellpad: if name == "tr" || name == "tbody" || name == "thead" || name == "tfoot" {
            parent.cellpad
        } else {
            0.0
        },
        close: format!("</{name}>"),
    };
    let width = attr(&attrs, "width").to_string();
    let css_width = css::get(&d, "width").map(String::from);
    let (img_w, img_h) = (
        attr(&attrs, "width").to_string(),
        attr(&attrs, "height").to_string(),
    );
    let mut a: Vec<(String, String)> = attrs
        .into_iter()
        .filter(|(k, _)| {
            !matches!(
                k.as_str(),
                "class" | "id" | "bgcolor" | "color" | "face" | "style" | "width" | "height"
            )
        })
        .collect();
    css::remove(&mut d, |k| k == "width");
    // A cell's percentage width (attribute or style) is kept, and a narrow
    // one (an avatar's or a count's column); wider pixel widths reflow,
    // unless the cell fixes the mail's column (`layout`).
    let cell_w = css_width
        .clone()
        .filter(|w| !w.trim().is_empty())
        .or_else(|| (!width.is_empty()).then(|| width.clone()))
        .and_then(|w| match px(&w) {
            Some(p) if p < NARROW => Some(format!("{p}")),
            Some(_) => None,
            None => Some(w.trim().to_string()),
        });
    let column = css_width
        .as_deref()
        .and_then(px)
        .or(px(&width))
        .filter(|w| *w >= WIDE && !parent.fixed);
    let bg_style = bg.map(|c| format!("background-color: {}", to_hex(c)));

    let html = match name {
        "img" => {
            let src = a
                .iter()
                .find(|(k, _)| k == "src")
                .map_or("", |(_, v)| v.as_str());
            let w = css_width.as_deref().and_then(px).or(px(&img_w));
            let h = css_height.or(px(&img_h));
            if src == HELD {
                return (images::held(attr(&a, "alt"), w, h), frame);
            }
            if let Some(w) = w {
                a.push(("width".into(), format!("{w}")));
            }
            if let Some(h) = h.filter(|_| w.is_some()) {
                a.push(("height".into(), format!("{h}")));
            }
            start(name, &with_style(a, &d))
        }
        "a" if bg.is_some() || border_width(&d, &a) > 0.0 => {
            // A button: Qt would draw its background as a text highlight.
            let bw = border_width(&d, &a);
            let mut t = vec![
                ("cellspacing".to_string(), "0".to_string()),
                ("cellpadding".into(), "0".into()),
            ];
            if center {
                t.push(("align".into(), "center".into()));
            }
            let mut ts = bg_style.clone().into_iter().collect::<Vec<_>>();
            if bw > 0.0 {
                t.push(("border".into(), format!("{bw}")));
                ts.push(format!(
                    "border-color: {}; border-style: solid; border-collapse: collapse",
                    border_colour(&d, look).unwrap_or_else(|| to_hex(eff_fg))
                ));
            }
            t.push(("style".into(), ts.join("; ")));
            let pad = padding(&d, ["10px", "18px", "10px", "18px"]);
            drop_box(&mut d);
            css::remove(&mut d, |k| k == "text-align");
            if css::get(&d, "text-decoration").is_none() {
                css::set(&mut d, "text-decoration", "none");
            }
            frame.close = "</a></td></tr></table>".into();
            format!(
                "{}<tr><td style=\"{pad}\">{}",
                start("table", &t),
                start(name, &with_style(a, &d))
            )
        }
        "td" | "th" if bg.is_some() => {
            // The background moves to a table inside the cell, which fills
            // the padding too.
            let p = format!("{}px", parent.cellpad);
            let pad = padding(&d, [p.as_str(); 4]);
            drop_box(&mut d);
            let zero = SIDES.map(|s| format!("padding-{s}: 0")).join("; ");
            if let Some(p) = cell_w {
                a.push(("width".into(), p));
            }
            let inner_align = a
                .iter()
                .find(|(k, _)| k == "align")
                .map(|(_, v)| format!(" align=\"{}\"", escape(v)));
            let outer = with_style(a, &Decls::new());
            let mut outer_start = start(name, &outer);
            outer_start.insert_str(outer_start.len() - 1, &format!(" style=\"{zero}\""));
            frame.close = format!("</td></tr></table></{name}>");
            format!(
                "{outer_start}<table width=\"100%\" cellspacing=\"0\" cellpadding=\"0\" style=\"{}\"><tr><td{} style=\"{pad}; {}\">",
                bg_style.unwrap_or_default(),
                inner_align.unwrap_or_default(),
                css::to_style(&d)
            )
        }
        "div" | "p" | "center" | "blockquote" if bg.is_some() || has_padding(&d) => {
            let pad = padding(&d, ["0"; 4]);
            let margins: Vec<String> = ["margin-top", "margin-bottom"]
                .iter()
                .filter_map(|k| css::get(&d, k).map(|v| format!("{k}: {v}")))
                .collect();
            drop_box(&mut d);
            let ts = bg_style
                .into_iter()
                .chain(margins)
                .collect::<Vec<_>>()
                .join("; ");
            let al = if center { " align=\"center\"" } else { "" };
            frame.close = "</td></tr></table>".into();
            format!(
                "<table width=\"100%\" cellspacing=\"0\" cellpadding=\"0\" style=\"{ts}\"><tr><td{al} style=\"{pad}; {}\">",
                css::to_style(&d)
            )
        }
        "table" => {
            frame.cellpad = px(attr(&a, "cellpadding")).unwrap_or(0.0);
            let w = css_width.as_deref().unwrap_or(&width);
            let mut wrap = String::new();
            if !w.is_empty() {
                // The mail's column fills a wrapper cell the window pads to
                // its width (`column`); a fixed table inside it fills it.
                let keep = match px(w) {
                    Some(p) if p >= WIDE => "100%".to_string(),
                    Some(p) => format!("{p}"),
                    None => w.to_string(),
                };
                if let Some(p) = column {
                    frame.fixed = true;
                    let centred = auto_margins
                        || parent.center
                        || attr(&a, "align").eq_ignore_ascii_case("center");
                    a.retain(|(k, _)| k != "align");
                    wrap = column_start(p, centred);
                    frame.close = format!("</table>{COLUMN_END}");
                }
                a.push(("width".to_string(), keep));
            }
            let bw = border_width(&d, &a);
            let colour = border_colour(&d, look);
            css::remove(&mut d, |k| k.starts_with("border"));
            a.retain(|(k, _)| k != "border");
            if bw > 0.0 {
                a.push(("border".into(), format!("{bw}")));
                css::set(&mut d, "border-collapse", "collapse");
                css::set(&mut d, "border-style", "solid");
                if let Some(c) = colour {
                    css::set(&mut d, "border-color", &c);
                }
            }
            if let Some(c) = bg {
                css::set(&mut d, "background-color", &to_hex(c));
            }
            wrap + &start(name, &with_style(a, &d))
        }
        "td" | "th" if column.is_some() => {
            // The mail's column: its content in a wrapper cell the window
            // pads to its width (Qt sizes cells by their content).
            frame.fixed = true;
            frame.close = format!("{COLUMN_END}</{name}>");
            let mut s = start(name, &with_style(a, &d));
            s.push_str(&column_start(column.unwrap_or(WIDE), true));
            if center {
                s.insert_str(s.len() - 1, " align=\"center\"");
            }
            s
        }
        _ => {
            if let Some(p) = cell_w.filter(|_| matches!(name, "td" | "th")) {
                a.push(("width".into(), p));
            }
            if let Some(c) = bg {
                css::set(&mut d, "background-color", &to_hex(c));
            }
            start(name, &with_style(a, &d))
        }
    };
    (html, frame)
}
