//! A box's padding and borders, read from a mail's declarations for the
//! tables the painter rebuilds boxes as (`element`).

use super::{Look, attr, colour_of, px};
use crate::content::colour::to_hex;
use crate::content::css::{self, Decls};

pub(super) const SIDES: [&str; 4] = ["top", "right", "bottom", "left"];

pub(super) fn padding(d: &Decls, fallback: [&str; 4]) -> String {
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

pub(super) fn has_padding(d: &Decls) -> bool {
    SIDES.iter().any(|s| {
        css::get(d, &format!("padding-{s}"))
            .and_then(px)
            .is_some_and(|p| p > 0.0)
    })
}

pub(super) fn border_width(d: &Decls, attrs: &[(String, String)]) -> f32 {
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

/// A border's colour, recoloured with the backgrounds in a themed look.
pub(super) fn border_colour(d: &Decls, look: &Look) -> Option<String> {
    [
        "border-color",
        "border-top-color",
        "border-bottom-color",
        "border-left-color",
    ]
    .iter()
    .find_map(|k| colour_of(css::get(d, k)))
    .map(|c| to_hex(look.theme.map_or(c, |t| t.background(c))))
}

pub(super) fn drop_box(d: &mut Decls) {
    css::remove(d, |k| {
        k.starts_with("padding")
            || k.starts_with("border")
            || k.starts_with("margin")
            || k.starts_with("background")
    });
}
