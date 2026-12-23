//! Pictures keep their shape (the owner's report: some were squeezed or
//! stretched sideways). The fixtures' pictures are real bitmaps of known
//! size; `export_pictures_for_the_gallery` writes the painted mails for
//! `tools/gallery/img-probe.qml`, which measures what litehtml draws.

use base64::Engine;

use super::*;
use crate::domain::message::Parsed;

/// A BMP of `w` x `h` with a frame and a diagonal, so a squeeze shows.
fn bmp(w: u32, h: u32, rgb: [u8; 3]) -> String {
    let row = (w * 3).div_ceil(4) * 4;
    let size = 54 + row * h;
    let mut b = Vec::with_capacity(size as usize);
    b.extend(b"BM");
    b.extend(size.to_le_bytes());
    b.extend([0u8; 4]);
    b.extend(54u32.to_le_bytes());
    b.extend(40u32.to_le_bytes());
    b.extend(w.to_le_bytes());
    b.extend(h.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(24u16.to_le_bytes());
    b.extend([0u8; 24]);
    for y in 0..h {
        for x in 0..w {
            let edge = x < 4 || y < 4 || x + 4 >= w || y + 4 >= h;
            let diag = (x * h).abs_diff(y * w) < w.max(h) * 2;
            let c = if edge || diag { [255, 255, 255] } else { rgb };
            b.extend([c[2], c[1], c[0]]);
        }
        b.extend(std::iter::repeat_n(0u8, (row - w * 3) as usize));
    }
    format!(
        "data:image/bmp;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(b)
    )
}

/// (name, mail): every picture's own shape is 2:1 unless its name says.
fn fixtures() -> Vec<(&'static str, String)> {
    let two = bmp(200, 100, [200, 60, 60]);
    let sq = bmp(120, 120, [60, 160, 60]);
    let hero = bmp(800, 250, [60, 80, 200]);
    let page = |inner: String| format!("<html><body>{inner}</body></html>");
    let col = |inner: String| {
        page(format!(
            "<table width=\"600\" align=\"center\"><tr><td>{inner}</td></tr></table>"
        ))
    };
    vec![
        (
            "both",
            col(format!(r#"<img src="{two}" width="500" height="250">"#)),
        ),
        (
            "width-only",
            col(format!(r#"<img src="{two}" width="250">"#)),
        ),
        (
            "height-only",
            col(format!(r#"<img src="{two}" height="120">"#)),
        ),
        (
            "css-100-and-height",
            col(format!(
                r#"<img src="{two}" style="width:100%" height="150">"#
            )),
        ),
        (
            "attr-100-and-height",
            col(format!(r#"<img src="{two}" width="100%" height="150">"#)),
        ),
        (
            "max-width",
            col(format!(
                r#"<img src="{two}" width="500" height="250" style="max-width:300px">"#
            )),
        ),
        (
            "max-width-bare",
            col(format!(r#"<img src="{two}" style="max-width:150px">"#)),
        ),
        (
            "css-sizes",
            col(format!(
                r#"<img src="{two}" style="width:320px;height:160px">"#
            )),
        ),
        (
            "halves",
            col(format!(
                r#"<table width="552"><tr><td width="276"><img src="{two}" width="276" height="138"></td><td width="276"><img src="{two}" width="276" height="138"></td></tr></table>"#
            )),
        ),
        (
            "three-squares",
            col(format!(
                r#"<table width="600"><tr><td width="200"><img src="{sq}" width="180" height="180"></td><td width="200"><img src="{sq}" width="180" height="180"></td><td width="200"><img src="{sq}" width="180" height="180"></td></tr></table>"#
            )),
        ),
        (
            "discourse-avatar",
            col(format!(
                r#"<table width="100%" class="digest-post"><tr><td width="60" valign="top" style="width:60px"><img src="{sq}" width="45" height="45" style="border-radius:50%;display:block"></td><td style="padding-left:12px"><p>sam replied in NixOS Discourse: a post with a few lines of text so the cell has something to wrap around, long enough for two lines at least.</p></td></tr></table>"#
            )),
        ),
        (
            "discourse-avatar-css",
            col(format!(
                r#"<table><tr><td style="width:45px;vertical-align:top"><img src="{sq}" style="width:45px;height:45px;border-radius:50%"></td><td>sam wrote a post with enough text to take all the room that the row can give it, wrapping a few times.</td></tr></table>"#
            )),
        ),
        (
            "discourse-inline-avatar",
            col(format!(
                r#"<p><img src="{sq}" width="20" height="20" style="border-radius:50%;vertical-align:middle"> <b>sam</b> posted a long line of text next to a tiny round avatar so that it wraps</p>"#
            )),
        ),
        (
            "order-row",
            col(format!(
                r#"<table width="600"><tr><td width="100"><img src="{sq}" width="100" height="100"></td><td>Product with a long name that wraps in its cell</td><td width="60" align="right">1</td><td width="80" align="right">19,90</td></tr></table>"#
            )),
        ),
        (
            "order-row-100",
            col(format!(
                r#"<table width="100%"><tr><td width="15%"><img src="{sq}" width="100%" height="90" style="display:block"></td><td>Product with a long name that wraps in its cell</td><td width="10%">1</td><td width="15%">19,90</td></tr></table>"#
            )),
        ),
        (
            "order-row-css",
            col(format!(
                r#"<table style="width:100%"><tr><td style="width:100px"><img src="{sq}" style="width:100%;height:100px"></td><td>Product with a long name that wraps in its cell</td><td>1</td><td>19,90</td></tr></table>"#
            )),
        ),
        (
            "hero",
            page(format!(r#"<img src="{hero}" width="800" height="250">"#)),
        ),
        (
            "fixed-row-pixels",
            col(format!(
                r#"<table width="600"><tr><td width="150"><img src="{sq}" width="150" height="150"></td><td width="450"><img src="{two}" width="450" height="225"></td></tr></table>"#
            )),
        ),
    ]
}

#[test]
fn export_pictures_for_the_gallery() {
    let Ok(path) = std::env::var("MAIL_GALLERY_PICTURES") else {
        return;
    };
    let out: serde_json::Map<String, serde_json::Value> = fixtures()
        .into_iter()
        .map(|(k, h)| {
            let p = Parsed {
                html: Some(h),
                ..Default::default()
            };
            let b = body(
                &p,
                false,
                false,
                false,
                adapt::Theme::new("#24273a", "#cad3f5"),
            );
            (
                k.into(),
                serde_json::json!({ "html": b.html, "ink": b.ink }),
            )
        })
        .collect();
    std::fs::write(path, serde_json::Value::Object(out).to_string()).unwrap();
}

/// Every `<img …>` tag of a painted mail.
fn img_tags(html: &str) -> Vec<String> {
    html.split("<img")
        .skip(1)
        .map(|t| {
            let t = t.split('>').next().unwrap_or("");
            let src = t.find("src=\"").map_or(0, |i| i + 5);
            let end = t[src..].find('"').map_or(src, |j| src + j);
            format!("{}{}", &t[..src], &t[end..])
        })
        .collect()
}

#[test]
fn a_picture_with_a_width_keeps_no_height_of_its_own() {
    for (name, h) in fixtures() {
        let p = Parsed {
            html: Some(h),
            ..Default::default()
        };
        let b = body(
            &p,
            false,
            false,
            false,
            adapt::Theme::new("#24273a", "#cad3f5"),
        );
        let tags = img_tags(&b.html);
        assert!(!tags.is_empty(), "{name}");
        for t in tags {
            assert!(t.contains("max-width: 100%"), "{name}: {t}");
            let sized = t.contains(" width=") || t.contains("\"width: ") || t.contains("; width: ");
            if sized {
                assert!(!t.contains(" height="), "{name}: {t}");
                assert!(t.contains("height: auto"), "{name}: {t}");
            }
        }
    }
}

#[test]
fn a_picture_with_a_height_only_keeps_it() {
    let h = r#"<img src="data:image/gif;base64,R0lGODlhAQABAAAAACw=" height="40">"#;
    let p = Parsed {
        html: Some(h.into()),
        ..Default::default()
    };
    let b = body(
        &p,
        false,
        false,
        false,
        adapt::Theme::new("#24273a", "#cad3f5"),
    );
    assert!(b.html.contains("height=\"40\""), "{}", b.html);
}
