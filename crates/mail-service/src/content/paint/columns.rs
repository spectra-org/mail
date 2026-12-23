//! Fixed cell widths (M15) that would hold the layout wider than a narrow
//! pane. A row's one wide cell (a mail's 600-650 px column between side
//! cells) fills the row and holds its content in a centred block of at
//! most its width; a row of pixel cells that add up to a wide layout
//! (two 276 px halves) gets their shares in percent. Narrow cells
//! (avatars, counts) beside text keep their width.

use std::collections::HashMap;

use super::element::WIDE;
use super::{attr, px};
use crate::content::css;
use crate::content::markup::{Tok, VOID};

#[derive(Debug, PartialEq)]
pub(super) enum Cell {
    /// The row's column: full width, its content at most this wide.
    Column(f32),
    /// A share of its row, in percent.
    Share(String),
}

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

fn row(cells: &[(usize, Option<String>)], out: &mut HashMap<usize, Cell>) {
    let pixels: Vec<(usize, f32)> = cells
        .iter()
        .filter_map(|(i, w)| w.as_deref().and_then(px).map(|p| (*i, p)))
        .collect();
    let wide: Vec<&(usize, f32)> = pixels.iter().filter(|(_, p)| *p >= WIDE).collect();
    if let [(i, p)] = wide[..] {
        out.insert(*i, Cell::Column(*p));
        return;
    }
    let sum: f32 = pixels.iter().map(|(_, p)| p).sum();
    if sum >= WIDE && pixels.len() == cells.len() {
        for (i, p) in pixels {
            out.insert(i, Cell::Share(format!("{}%", (p / sum * 100.0).round())));
        }
    }
}

/// Token index of a cell → what its width becomes.
pub(super) fn cells(tokens: &[Tok]) -> HashMap<usize, Cell> {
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
                    row(&cells, &mut out);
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
    use super::{Cell, cells};
    use crate::content::markup::tokens;

    #[test]
    fn a_column_fills_its_row_pixel_halves_become_shares() {
        let h = r#"<table><tr><td>a</td><td width="650"><table><tr><td>in</td><td width="20">x</td></tr></table></td><td></td></tr></table>"#;
        let t = tokens(h);
        let c = cells(&t);
        assert_eq!(c.len(), 1, "{c:?}");
        assert!(c.values().all(|w| *w == Cell::Column(650.0)));
        let halves =
            tokens(r#"<table><tr><td width="276">a</td><td width="276">b</td></tr></table>"#);
        let c = cells(&halves);
        assert!(
            c.len() == 2 && c.values().all(|w| *w == Cell::Share("50%".into())),
            "{c:?}"
        );
        let avatar = tokens(r#"<table><tr><td width="40">a</td><td>b</td></tr></table>"#);
        assert!(cells(&avatar).is_empty());
    }
}
