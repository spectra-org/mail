//! One element painted for Qt's rich text (see `paint`): its colours made
//! readable, its box rebuilt where Qt would draw it wrong.
//! Qt facts (probed, Qt 6 via Quickshell 0.3): a table's background fills
//! the table, its cells' padding included; a cell's or a block's
//! background covers only its content, never its padding; an inline
//! background is a text highlight (no padding, no radius); cell borders,
//! `border-radius` and percentage image widths are not drawn; the
//! `padding` shorthand with several values is not read.

use super::{Frame, Look, attr, colour_of, near_white, px};
use crate::content::colour::to_hex;
use crate::content::contrast;
use crate::content::css::{self, Decls, El};
use crate::content::markup::{escape, start};
use crate::content::sanitize::HELD;

const SIDES: [&str; 4] = ["top", "right", "bottom", "left"];

/// Fixed layout widths at or above this become the pane's width.
const WIDE: f32 = 300.0;

fn padding(d: &Decls, fallback: [&str; 4]) -> String {
    let any = SIDES
        .iter()
        .any(|s| css::get(d, &format!("padding-{s}")).is_some());
    SIDES
        .iter()
        .zip(fallback)
        .map(|(s, f)| {
            let k = format!("padding-{s}");
            let v = if any {
                css::get(d, &k).unwrap_or("0")
            } else {
                f
            };
            format!("{k}: {v}")
        })
        .collect::<Vec<_>>()
        .join("; ")
}

fn has_padding(d: &Decls) -> bool {
    SIDES.iter().any(|s| {
        css::get(d, &format!("padding-{s}"))
            .and_then(px)
            .is_some_and(|p| p > 0.0)
    })
}

fn border_width(d: &Decls, attrs: &[(String, String)]) -> f32 {
    let mut w = px(attr(attrs, "border")).unwrap_or(0.0);
    for k in ["border-width", "border-top-width", "border-bottom-width"] {
        if let Some(v) = css::get(d, k) {
            w = w.max(px(v).unwrap_or(match v.trim() {
                "thin" => 1.0,
                "medium" => 2.0,
                "thick" => 3.0,
                _ => 0.0,
            }));
        }
    }
    let style = css::get(d, "border-style").or(css::get(d, "border-top-style"));
    if style.is_some_and(|s| matches!(s.trim(), "none" | "hidden")) {
        0.0
    } else {
        w
    }
}

fn border_colour(d: &Decls) -> Option<String> {
    [
        "border-color",
        "border-top-color",
        "border-bottom-color",
        "border-left-color",
    ]
    .iter()
    .find_map(|k| colour_of(css::get(d, k)))
    .map(to_hex)
}

fn drop_box(d: &mut Decls) {
    css::remove(d, |k| {
        k.starts_with("padding")
            || k.starts_with("border")
            || k.starts_with("margin")
            || k.starts_with("background")
    });
}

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
    // Fonts are the window's (a mail's fonts are rarely installed: a serif
    // fallback); positioning and shadows Qt cannot draw.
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
        ) || k.starts_with("mso-")
            || k.starts_with("-webkit")
    });
    let is_a = name == "a";
    let mut bg = colour_of(css::get(&d, "background-color"));
    let mut fg = colour_of(css::get(&d, "color"));
    if let Some(t) = look.theme {
        if bg.is_some_and(near_white) {
            bg = None;
        }
        fg = fg.map(|c| t.foreground(c));
    }
    css::remove(&mut d, |k| k == "background-color" || k == "color");
    let eff_bg = bg.unwrap_or(parent.bg);
    let mut eff_fg = fg.unwrap_or(if is_a { look.link } else { parent.fg });
    if fg.is_some() || bg.is_some() || is_a {
        eff_fg = contrast::readable(eff_fg, eff_bg);
        css::set(&mut d, "color", &to_hex(eff_fg));
    }
    let align = attr(&attrs, "align").to_ascii_lowercase();
    let text_align = css::get(&d, "text-align").unwrap_or("").trim().to_string();
    let center = text_align == "center"
        || (name != "table"
            && (align == "center" || (parent.center && align.is_empty() && text_align.is_empty())));
    let mut frame = Frame {
        name: name.to_string(),
        el,
        bg: eff_bg,
        fg: eff_fg,
        center,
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
    let bg_style = bg.map(|c| format!("background-color: {}", to_hex(c)));

    let html = match name {
        "img" => {
            let src = a
                .iter()
                .find(|(k, _)| k == "src")
                .map_or("", |(_, v)| v.as_str());
            let w = css_width.as_deref().and_then(px).or(px(&img_w));
            let h = css::get(&d, "height").and_then(px).or(px(&img_h));
            if src == HELD {
                // A held-back picture keeps no empty area: its alt text, small.
                let alt = attr(&a, "alt").trim().to_string();
                let tiny = w.is_some_and(|w| w <= 2.0) || h.is_some_and(|h| h <= 2.0);
                return (
                    if alt.is_empty() || tiny {
                        String::new()
                    } else {
                        format!(
                            "<span style=\"font-style: italic\">[{}]</span>",
                            escape(&alt)
                        )
                    },
                    frame,
                );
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
                    border_colour(&d).unwrap_or_else(|| to_hex(eff_fg))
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
            if !width.is_empty() && px(&width).is_none() {
                a.push(("width".into(), width.clone()));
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
        "div" if bg.is_some() || has_padding(&d) => {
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
            if !w.is_empty() {
                // Fixed layouts reflow: wide ones take the pane's width.
                let keep = match px(w) {
                    Some(p) if p >= WIDE => Some("100%".to_string()),
                    Some(p) => Some(format!("{p}")),
                    None => Some(w.to_string()),
                };
                a.extend(keep.map(|v| ("width".to_string(), v)));
            }
            let bw = border_width(&d, &a);
            let colour = border_colour(&d);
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
            start(name, &with_style(a, &d))
        }
        _ => {
            if !width.is_empty() && px(&width).is_none() && matches!(name, "td" | "th") {
                a.push(("width".into(), width));
            }
            if let Some(c) = bg {
                css::set(&mut d, "background-color", &to_hex(c));
            }
            start(name, &with_style(a, &d))
        }
    };
    (html, frame)
}
