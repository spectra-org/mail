//! Fixed columns (M15): a mail's 600-650 px column between empty side
//! cells, which a browser stretches alike to centre it. litehtml gives a
//! table's spare width to its last auto column instead (the column ends
//! up at the left), so the auto cells beside a wide fixed one get equal
//! percentage shares.

use std::collections::HashMap;

use super::element::WIDE;
use super::{attr, px};
use crate::content::css;
use crate::content::markup::{Tok, VOID};

fn width(attrs: &[(String, String)]) -> Option<String> {
    let style = css::parse(attr(attrs, "style"));
    css::get(&style, "width")
        .map(str::to_string)
        .or_else(|| Some(attr(attrs, "width").to_string()))
        .filter(|w| !w.trim().is_empty())
}

/// An open row: its direct cells (token index, width), and how deep
/// inside it the walk is.
type Row = (Vec<(usize, Option<String>)>, usize);

/// Token index of a cell → the width it gets.
pub(super) fn shares(tokens: &[Tok]) -> HashMap<usize, String> {
    let mut out = HashMap::new();
    let mut rows: Vec<Row> = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        match t {
            Tok::Start { name, attrs } if !VOID.contains(&name.as_str()) => {
                if name == "tr" {
                    // Its own end pops it: no depth for the row around.
                    rows.push((Vec::new(), 0));
                } else if let Some((cells, depth)) = rows.last_mut() {
                    if *depth == 0 && matches!(name.as_str(), "td" | "th") {
                        cells.push((i, width(attrs)));
                    }
                    *depth += 1;
                }
            }
            Tok::End(name) => {
                if name == "tr" && rows.last().is_some_and(|(_, d)| *d == 0) {
                    let (cells, _) = rows.pop().unwrap_or_default();
                    let fixed = cells
                        .iter()
                        .any(|(_, w)| w.as_deref().and_then(px).is_some_and(|w| w >= WIDE));
                    let auto: Vec<usize> = cells
                        .iter()
                        .filter(|(_, w)| w.is_none())
                        .map(|(i, _)| *i)
                        .collect();
                    if fixed && !auto.is_empty() {
                        let share = format!("{}%", 100 / auto.len());
                        out.extend(auto.into_iter().map(|i| (i, share.clone())));
                    }
                } else if let Some((_, depth)) = rows.last_mut() {
                    *depth = depth.saturating_sub(1);
                }
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::shares;
    use crate::content::markup::tokens;

    #[test]
    fn auto_cells_beside_a_column_share_the_rest() {
        let h = r#"<table><tr><td>a</td><td width="650"><table><tr><td>in</td><td width="20">x</td></tr></table></td><td></td></tr></table>"#;
        let t = tokens(h);
        let s = shares(&t);
        assert_eq!(s.len(), 2, "{s:?}");
        assert!(s.values().all(|w| w == "50%"));
        let narrow = tokens(r#"<table><tr><td>a</td><td width="120">b</td></tr></table>"#);
        assert!(shares(&narrow).is_empty());
    }
}
