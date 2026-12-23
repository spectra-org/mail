//! An allowed mail's remote pictures (M15): the window's HTML view draws
//! only `data:` pictures, so the service fetches the `https:` ones the
//! sanitiser kept (only for an allowed sender) and puts them in.

use std::collections::HashMap;

use base64::Engine;

const SRC: &str = " src=\"https://";

/// The pictures' URLs in painted HTML, each once (`&amp;` decoded).
pub fn urls(html: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (i, _) in html.match_indices(SRC) {
        let start = i + " src=\"".len();
        let Some(len) = html[start..].find('"') else {
            continue;
        };
        let url = html[start..start + len].replace("&amp;", "&");
        if !out.contains(&url) {
            out.push(url);
        }
    }
    out
}

/// The HTML with each fetched picture as a `data:` URL; a picture that
/// could not be fetched is left out (its `src` emptied).
pub fn inline(html: &str, got: &HashMap<String, (String, Vec<u8>)>) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(i) = rest.find(SRC) {
        let start = i + " src=\"".len();
        out.push_str(&rest[..start]);
        let len = rest[start..].find('"').unwrap_or(rest.len() - start);
        let url = rest[start..start + len].replace("&amp;", "&");
        if let Some((mime, bytes)) = got.get(&url) {
            out.push_str(&format!(
                "data:{mime};base64,{}",
                base64::engine::general_purpose::STANDARD.encode(bytes)
            ));
        }
        rest = &rest[start + len..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fetched_pictures_go_in_the_rest_go_away() {
        let h = r#"<img src="https://a.example/x.png?a=1&amp;b=2" alt="x"><img src="https://b.example/y.png"><img src="data:image/gif;base64,AA"><img src="https://a.example/x.png?a=1&amp;b=2">"#;
        assert_eq!(
            urls(h),
            ["https://a.example/x.png?a=1&b=2", "https://b.example/y.png"]
        );
        let got = HashMap::from([(
            "https://a.example/x.png?a=1&b=2".to_string(),
            ("image/png".to_string(), vec![1, 2, 3]),
        )]);
        let out = inline(h, &got);
        assert_eq!(
            out.matches("data:image/png;base64,AQID").count(),
            2,
            "{out}"
        );
        assert!(!out.contains("https://"), "{out}");
        assert!(out.contains("data:image/gif;base64,AA"));
    }
}
