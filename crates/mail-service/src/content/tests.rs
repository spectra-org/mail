//! The demo's HTML mail through the whole pipeline (M13): never a text
//! that reads below `contrast::MIN` on what it is drawn on.

use spectra_mail_fake::demo::html;

use super::colour::parse;
use super::*;
use crate::domain::message::Parsed;

const DARK: (&str, &str) = ("#24273a", "#cad3f5");
const LIGHT: (&str, &str) = ("#eff1f5", "#4c4f69");

fn run(h: &str, theme: (&str, &str), original: bool) -> Body {
    let p = Parsed {
        html: Some(h.into()),
        ..Default::default()
    };
    body(&p, false, original, adapt::Theme::new(theme.0, theme.1))
}

fn readable(b: &Body, theme: (&str, &str)) {
    let bg = parse(if b.paper.is_empty() {
        theme.0
    } else {
        &b.paper
    })
    .unwrap();
    let bad = paint::audit(&b.html, bg, parse(&b.ink).unwrap());
    assert!(bad.is_empty(), "{} look: {bad:?}\n{}", b.look, b.html);
}

#[test]
fn every_fixture_reads_in_every_look() {
    let plain = r#"<p style="color:#333333">Hi, <span style="color:#8a1c1c">see you</span> at <a href="https://x.example.org">the place</a>.</p>"#;
    for h in [
        html::news(),
        html::receipt(),
        html::dark(),
        html::booking(),
        plain.into(),
    ] {
        for theme in [DARK, LIGHT] {
            for original in [false, true] {
                readable(&run(&h, theme, original), theme);
            }
        }
    }
}

#[test]
fn designed_mail_on_its_paper_plain_mail_themed() {
    let b = run(&html::booking(), DARK, false);
    assert_eq!(b.look, "designed");
    assert_eq!(b.paper, "#f5f5f5", "the body's background");
    // The class rules are inlined: the grey box and its labels survive.
    assert!(
        b.html.contains("#f2f2f2") && b.html.contains("#595959"),
        "{}",
        b.html
    );
    assert!(!b.html.contains("class="));
    // The hidden preheader is gone; the dark @media rules are not applied.
    assert!(!b.html.contains("Zahlungsinformationen</span>"));
    assert!(!b.html.contains("#262626"));
    let night = run(&html::dark(), DARK, false);
    assert_eq!(
        (night.look.as_str(), night.paper.as_str()),
        ("designed", "#0d0d12")
    );
    let receipt = run(&html::receipt(), DARK, false);
    assert_eq!(receipt.look, "themed");
    assert!(receipt.paper.is_empty());
    assert_eq!(run(&html::receipt(), DARK, true).paper, "#ffffff");
}

#[test]
fn buttons_become_tables_backgrounds_fill_padding() {
    let b = run(&html::booking(), DARK, false);
    let pay = b.html.find("Jetzt bezahlen").unwrap();
    let before = &b.html[..pay];
    let table = before.rfind("<table").unwrap();
    assert!(
        before[table..].contains("background-color: #006ce4"),
        "{}",
        &before[table..]
    );
    assert!(before[table..].contains("padding-left: 16px"));
    // The outlined one: a bordered table, no highlight.
    let details = b.html.find("Zahlungsangaben").unwrap();
    let t = b.html[..details].rfind("<table").unwrap();
    assert!(
        b.html[t..details].contains("border=\"1\""),
        "{}",
        &b.html[t..details]
    );
}

#[test]
fn layout_fits_the_pane_and_held_pictures_collapse() {
    let b = run(&html::news(), DARK, false);
    assert!(
        !b.html.contains("width=\"600\"") && !b.html.contains("width=\"276\""),
        "{}",
        b.html
    );
    assert!(
        !b.html.contains("height=\"240\""),
        "a held-back poster keeps no space"
    );
    assert!(b.html.contains("films]"), "the poster's alt text instead");
    assert!(!b.html.contains("Georgia"), "the window's font");
    assert!(!b.html.contains("<img"), "{}", b.html);
}

/// The gallery's HTML pages (tools/gallery/render.sh): the demo's mail as
/// this pipeline paints it in the dark theme, written to `MAIL_GALLERY_HTML`.
#[test]
#[ignore]
fn export_for_the_gallery() {
    let Ok(path) = std::env::var("MAIL_GALLERY_HTML") else {
        return;
    };
    let out = serde_json::json!({
        "booking": run(&html::booking(), DARK, false),
        "news": run(&html::news(), DARK, false),
        "newsOriginal": run(&html::news(), DARK, true),
        "dark": run(&html::dark(), DARK, false),
        "receipt": run(&html::receipt(), DARK, false),
    });
    std::fs::write(path, out.to_string()).unwrap();
}
