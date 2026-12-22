//! A message's content for the window (M9): plain text from HTML, the
//! sanitised HTML with remote content held back, and its themed look.

pub mod adapt;
pub mod colour;
pub mod sanitize;
pub mod text;

use spectra_mail_core::model::Body;

use crate::domain::message::Parsed;

/// What the window draws of a parsed message.
pub fn body(p: &Parsed, remote: bool, original: bool, theme: adapt::Theme) -> Body {
    let Some(html) = &p.html else {
        return Body {
            text: p.text.clone(),
            allowed: remote,
            ..Default::default()
        };
    };
    // Mails with their own dark styles know best: shown as they are.
    let own_dark = html.contains("prefers-color-scheme") || html.contains("color-scheme");
    let adapted = !original && theme.dark && !own_dark;
    let safe = sanitize::sanitize(html, &p.inline, remote, adapted.then_some(theme));
    let page = if adapted {
        format!(
            "<div style=\"color: {}\">{}</div>",
            colour::to_hex(theme.text),
            safe.html
        )
    } else if theme.dark {
        // The original in a dark window: its own white page.
        format!(
            "<table width=\"100%\" bgcolor=\"#ffffff\" cellpadding=\"12\"><tr><td style=\"color: #000000\">{}</td></tr></table>",
            safe.html
        )
    } else {
        safe.html
    };
    Body {
        text: p.text.clone(),
        html: page,
        blocked: safe.blocked,
        allowed: remote,
        look: if adapted { "adapted" } else { "original" }.into(),
        missing: false,
    }
}
