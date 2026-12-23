//! Fixed-width layouts (M14): a mail's 600-650 px column, centred the way
//! a browser does it. Qt sizes cells by their content and reads no
//! `max-width`, so the empty spacer cells beside a fixed column (which a
//! browser stretches to centre it) go, and the column itself becomes one
//! centred table of that width (the window narrows it to the pane).

use std::collections::HashSet;

use super::{attr, px};
use crate::content::css;
use crate::content::markup::{Tok, VOID};

/// Layout widths at or above this are a mail's column.
pub(super) const WIDE: f32 = 300.0;

pub(super) const COLUMN_END: &str = "</td></tr></table>";

/// A wrapper cell for the mail's column, `width` px wide, centred or at
/// the left. Qt keeps a pixel or percentage width only on a top-level
/// table, so the window turns `data-column` into side padding for the
/// pane it has (MessageBody's `fit`).
pub(super) fn column_start(width: f32, centred: bool) -> String {
    format!(
        "<table width=\"100%\" cellspacing=\"0\" cellpadding=\"0\"><tr><td data-column=\"{width}\" data-side=\"{}\">",
        if centred { "both" } else { "right" }
    )
}

/// A `width` attribute or a `width` in the style that fixes a column.
pub(super) fn wide(attrs: &[(String, String)]) -> Option<f32> {
    let style = css::parse(attr(attrs, "style"));
    css::get(&style, "width")
        .and_then(px)
        .or_else(|| px(attr(attrs, "width")))
        .filter(|w| *w >= WIDE)
}

fn blank(s: &str) -> bool {
    s.replace("&nbsp;", "")
        .replace("&#xA0;", "")
        .replace("&#160;", "")
        .replace('\u{a0}', "")
        .trim()
        .is_empty()
}

struct Open {
    name: String,
    at: usize,
    content: bool,
    wide: bool,
    /// A row's cells: (token index, has content, fixes a column).
    cells: Vec<(usize, bool, bool)>,
}

/// The token indices of spacer cells: empty cells (no text, no picture) in
/// a row whose other cell fixes a column or holds one.
pub(super) fn spacers(tokens: &[Tok]) -> HashSet<usize> {
    let mut out = HashSet::new();
    let mut stack: Vec<Open> = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        match t {
            Tok::Start { name, attrs } => {
                if name == "img" {
                    stack.iter_mut().for_each(|o| o.content = true);
                }
                if !VOID.contains(&name.as_str()) {
                    stack.push(Open {
                        name: name.clone(),
                        at: i,
                        content: false,
                        wide: matches!(name.as_str(), "td" | "th") && wide(attrs).is_some(),
                        cells: Vec::new(),
                    });
                }
            }
            Tok::Text(s) if !blank(s) => stack.iter_mut().for_each(|o| o.content = true),
            Tok::Text(_) => {}
            Tok::End(n) => {
                let Some(pos) = stack.iter().rposition(|o| &o.name == n) else {
                    continue;
                };
                while stack.len() > pos {
                    let o = stack.pop().expect("an open element");
                    match o.name.as_str() {
                        "td" | "th" => {
                            // A cell holding the column is wide too (an
                            // outer layout table's spacers go as well).
                            if o.wide {
                                stack
                                    .iter_mut()
                                    .filter(|p| matches!(p.name.as_str(), "td" | "th"))
                                    .for_each(|p| p.wide = true);
                            }
                            if let Some(row) = stack.iter_mut().rev().find(|r| r.name == "tr") {
                                row.cells.push((o.at, o.content, o.wide));
                            }
                        }
                        "tr" if o.cells.iter().any(|c| c.2) => {
                            out.extend(o.cells.iter().filter(|c| !c.1).map(|c| c.0));
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::markup::tokens;

    #[test]
    fn empty_cells_beside_a_column_are_spacers() {
        let h = "<table><tr><td><table><tr><td><table><tr><td height=\"400\">&nbsp;</td></tr></table></td>\
<td width=\"650\">Hello</td><td></td></tr></table></td><td></td></tr></table>\
<table><tr><td></td><td>Data</td></tr></table>";
        let t = tokens(h);
        let s = spacers(&t);
        let names: Vec<&str> = s
            .iter()
            .map(|i| match &t[*i] {
                Tok::Start { name, .. } => name.as_str(),
                _ => "",
            })
            .collect();
        // The data table's empty cell (no column beside it) stays.
        assert_eq!(names, ["td", "td", "td"], "{s:?}");
    }
}
