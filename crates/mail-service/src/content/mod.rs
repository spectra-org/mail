//! A message's content for the window (M9, M14): plain text from HTML, the
//! sanitised HTML with remote content held back, painted for Qt's rich
//! text with its colours readable.
//! The colour rule (M14, HR1a): a mail that paints its own backgrounds is
//! shown as designed on its own paper (a card in the window, like Proton
//! and Apple Mail), or, when the user picks it, adapted to the theme with
//! its backgrounds (HR1c); a plain mail takes the theme's colours. Either
//! way no text reads below `contrast::MIN` on the background it is drawn on.

pub mod adapt;
pub mod colour;
pub mod contrast;
pub mod css;
pub mod markup;
pub mod paint;
pub mod remote;
pub mod sanitize;
pub mod text;

#[cfg(test)]
mod pictures_tests;
#[cfg(test)]
mod tests;

use spectra_mail_core::model::Body;

use crate::domain::message::Parsed;
use colour::{Rgb, to_hex};

const WHITE: Rgb = Rgb(1.0, 1.0, 1.0);
/// Links without a colour of their own, before they are made readable.
const LINK: Rgb = Rgb(0.10, 0.45, 0.91);

/// What the window draws of a parsed message. A designed mail is shown as
/// designed (which is as sent), or recoloured to the theme with `adapt`
/// (HR1c); a plain one themed, or as sent with `original`.
pub fn body(p: &Parsed, remote: bool, original: bool, adapt: bool, theme: adapt::Theme) -> Body {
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
    let page_bg = paint::colour_of(css::get(&page, "background-color"));
    let (look, name) = if (designed && !adapt) || (!designed && original) {
        let paper = page_bg.unwrap_or(WHITE);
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
        (look, if designed { "designed" } else { "original" })
    } else {
        // An adapted designed mail keeps its page as a card a step off the
        // window's surface; a plain one sits on the surface.
        let bg = match page_bg {
            Some(c) if designed => theme.background(c),
            _ => theme.surface,
        };
        let ink =
            paint::colour_of(css::get(&page, "color")).map_or(theme.text, |c| theme.foreground(c));
        let look = paint::Look {
            theme: Some(theme),
            bg,
            fg: contrast::readable(ink, bg),
            link: theme.foreground(LINK),
        };
        (look, if designed { "adapted" } else { "themed" })
    };
    Body {
        text: p.text.clone(),
        html: paint::paint(&safe.html, &sheet, &look),
        blocked: safe.blocked,
        allowed: remote,
        look: name.into(),
        designed,
        paper: if name == "themed" {
            String::new()
        } else {
            to_hex(look.bg)
        },
        ink: to_hex(look.fg),
        missing: false,
    }
}
