//! A message's content for the window (M9, M14): plain text from HTML, the
//! sanitised HTML with remote content held back, painted for Qt's rich
//! text with its colours readable.
//! The colour rule (M14, HR1a): a mail that paints its own backgrounds is
//! shown as designed on its own paper (a card in the window, like Proton
//! and Apple Mail); a plain mail takes the theme's colours. Either way no
//! text reads below `contrast::MIN` on the background it is drawn on.

pub mod adapt;
pub mod colour;
pub mod contrast;
pub mod css;
pub mod markup;
pub mod paint;
pub mod sanitize;
pub mod text;

#[cfg(test)]
mod tests;

use spectra_mail_core::model::Body;

use crate::domain::message::Parsed;
use colour::{Rgb, to_hex};

const WHITE: Rgb = Rgb(1.0, 1.0, 1.0);
/// Links without a colour of their own, before they are made readable.
const LINK: Rgb = Rgb(0.10, 0.45, 0.91);

/// What the window draws of a parsed message.
pub fn body(p: &Parsed, remote: bool, original: bool, theme: adapt::Theme) -> Body {
    let Some(html) = &p.html else {
        return Body {
            text: p.text.clone(),
            allowed: remote,
            ..Default::default()
        };
    };
    let sheet = css::Sheet::from_html(html);
    let page = paint::body_decls(html, &sheet);
    let safe = sanitize::sanitize(html, &p.inline, remote);
    let designed = paint::designed(&safe.html, &sheet, &page);
    let (look, name) = if original || designed {
        let paper = paint::colour_of(css::get(&page, "background-color")).unwrap_or(WHITE);
        let dark_paper = contrast::luminance(paper) < 0.18;
        let ink = paint::colour_of(css::get(&page, "color")).unwrap_or(if dark_paper {
            Rgb(0.94, 0.94, 0.94)
        } else {
            Rgb(0.10, 0.10, 0.10)
        });
        let look = paint::Look {
            theme: None,
            bg: paper,
            fg: contrast::readable(ink, paper),
            link: LINK,
        };
        (
            look,
            if designed && !original {
                "designed"
            } else {
                "original"
            },
        )
    } else {
        let look = paint::Look {
            theme: Some(theme),
            bg: theme.surface,
            fg: contrast::readable(theme.text, theme.surface),
            link: theme.foreground(LINK),
        };
        (look, "themed")
    };
    Body {
        text: p.text.clone(),
        html: paint::paint(&safe.html, &sheet, &look),
        blocked: safe.blocked,
        allowed: remote,
        look: name.into(),
        paper: if look.theme.is_none() {
            to_hex(look.bg)
        } else {
            String::new()
        },
        ink: to_hex(look.fg),
        missing: false,
    }
}
