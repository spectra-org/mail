//! The bit of CSS mail needs (M13): declarations with their shorthands
//! expanded to the longhands Qt's rich text reads, and a mail's `<style>`
//! rules (type, class and id selectors, descendant chains) to inline them.
//! `@media`, pseudo classes and other selectors are skipped.

pub type Decls = Vec<(String, String)>;

pub fn get<'a>(d: &'a Decls, p: &str) -> Option<&'a str> {
    d.iter()
        .rev()
        .find(|(k, _)| k == p)
        .map(|(_, v)| v.as_str())
}

pub fn set(d: &mut Decls, p: &str, v: &str) {
    d.retain(|(k, _)| k != p);
    d.push((p.into(), v.into()));
}

pub fn remove(d: &mut Decls, pred: impl Fn(&str) -> bool) {
    d.retain(|(k, _)| !pred(k));
}

pub fn to_style(d: &Decls) -> String {
    d.iter()
        .map(|(k, v)| format!("{k}: {v}"))
        .collect::<Vec<_>>()
        .join("; ")
}

/// Splits on `sep` outside parentheses (a `data:` URL holds `;`).
fn split_top(s: &str, sep: impl Fn(char) -> bool) -> Vec<&str> {
    let (mut out, mut depth, mut start) = (Vec::new(), 0i32, 0);
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            c if depth == 0 && sep(c) => {
                out.push(&s[start..i]);
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out.into_iter().filter(|x| !x.trim().is_empty()).collect()
}

/// A style attribute's declarations, shorthands expanded, in order.
pub fn parse(style: &str) -> Decls {
    let mut out = Decls::new();
    for decl in split_top(style, |c| c == ';') {
        let Some((p, v)) = decl.split_once(':') else {
            continue;
        };
        let p = p.trim().to_ascii_lowercase();
        let v = v.trim();
        let v = v
            .strip_suffix("!important")
            .map(str::trim)
            .unwrap_or(v)
            .to_string();
        expand(&p, &v, &mut out);
    }
    out
}

const SIDES: [&str; 4] = ["top", "right", "bottom", "left"];

fn expand(p: &str, v: &str, out: &mut Decls) {
    let t = split_top(v, char::is_whitespace);
    match p {
        "padding" | "margin" => {
            let pick = |i: usize| match (t.len(), i) {
                (1, _) => t[0],
                (2, 0 | 2) | (3, 0) => t[0],
                (2, _) | (3, 1 | 3) => t[1],
                (3, _) => t[2],
                _ => t.get(i).copied().unwrap_or("0"),
            };
            if !t.is_empty() {
                for (i, s) in SIDES.iter().enumerate() {
                    set(out, &format!("{p}-{s}"), pick(i));
                }
            }
        }
        "background" => {
            for x in t {
                if x.contains("url(") {
                    set(out, "background-image", x);
                } else if x == "transparent" || super::colour::parse(x).is_some() {
                    set(out, "background-color", x);
                }
            }
        }
        "border" | "border-top" | "border-right" | "border-bottom" | "border-left" => {
            for x in t {
                let part = if matches!(
                    x,
                    "none" | "solid" | "dashed" | "dotted" | "double" | "hidden"
                ) {
                    "style"
                } else if super::colour::parse(x).is_some() {
                    "color"
                } else {
                    "width"
                };
                set(out, &format!("{p}-{part}"), x);
            }
        }
        _ => set(out, p, v),
    }
}

/// An element as a selector sees it.
#[derive(Clone, Debug, Default)]
pub struct El {
    pub tag: String,
    pub classes: Vec<String>,
    pub id: String,
}

#[derive(Debug, Default)]
struct Compound {
    tag: Option<String>,
    classes: Vec<String>,
    id: Option<String>,
}

impl Compound {
    fn parse(s: &str) -> Option<Compound> {
        if s.contains([':', '[', '*']) {
            return None;
        }
        let mut c = Compound::default();
        let mut rest = s;
        let head = rest.find(['.', '#']).unwrap_or(rest.len());
        if head > 0 {
            c.tag = Some(rest[..head].to_ascii_lowercase());
        }
        rest = &rest[head..];
        while let Some(kind) = rest.chars().next() {
            let end = rest[1..].find(['.', '#']).map_or(rest.len(), |i| i + 1);
            let name = rest[1..end].to_string();
            if kind == '.' {
                c.classes.push(name);
            } else {
                c.id = Some(name);
            }
            rest = &rest[end..];
        }
        Some(c)
    }

    fn matches(&self, e: &El) -> bool {
        self.tag.as_ref().is_none_or(|t| *t == e.tag)
            && self.id.as_ref().is_none_or(|i| *i == e.id)
            && self.classes.iter().all(|c| e.classes.contains(c))
    }

    fn specificity(&self) -> u32 {
        u32::from(self.id.is_some()) * 100
            + self.classes.len() as u32 * 10
            + u32::from(self.tag.is_some())
    }
}

#[derive(Debug)]
struct Rule {
    chain: Vec<Compound>,
    spec: u32,
    decls: Decls,
}

/// A mail's `<style>` rules, in source order.
#[derive(Debug, Default)]
pub struct Sheet(Vec<Rule>);

impl Sheet {
    pub fn from_html(html: &str) -> Sheet {
        let lower = html.to_ascii_lowercase();
        let mut text = String::new();
        let mut at = 0;
        while let Some(i) = lower[at..].find("<style") {
            let open = at + i;
            let Some(gt) = lower[open..].find('>') else {
                break;
            };
            let body = open + gt + 1;
            let end = lower[body..]
                .find("</style")
                .map_or(lower.len(), |e| body + e);
            text.push_str(&html[body..end]);
            text.push('\n');
            at = end;
        }
        Sheet::parse(&text)
    }

    pub fn parse(css: &str) -> Sheet {
        let css = strip_comments(css);
        let mut rules = Vec::new();
        let mut rest = css.as_str();
        while let Some(open) = rest.find('{') {
            // An `@import …;` before the rule is dropped.
            let head = rest[..open].trim();
            let head = head.rsplit(';').next().unwrap_or(head).trim();
            let close = block_end(rest, open);
            if !head.starts_with('@') {
                let decls = parse(&rest[open + 1..close]);
                for sel in head.split(',') {
                    let chain: Option<Vec<Compound>> = sel
                        .replace('>', " ")
                        .split_whitespace()
                        .map(Compound::parse)
                        .collect();
                    if let Some(chain) = chain.filter(|c| !c.is_empty()) {
                        let spec = chain.iter().map(Compound::specificity).sum();
                        rules.push(Rule {
                            chain,
                            spec,
                            decls: decls.clone(),
                        });
                    }
                }
            }
            rest = &rest[(close + 1).min(rest.len())..];
        }
        Sheet(rules)
    }

    /// The declarations the rules give `el` under `ancestors` (outermost
    /// first), weakest first.
    pub fn decls(&self, ancestors: &[&El], el: &El) -> Decls {
        let mut hits: Vec<(u32, usize, &Rule)> = self
            .0
            .iter()
            .enumerate()
            .filter(|(_, r)| matches(&r.chain, ancestors, el))
            .map(|(i, r)| (r.spec, i, r))
            .collect();
        hits.sort_by_key(|h| (h.0, h.1));
        let mut out = Decls::new();
        for (_, _, r) in hits {
            for (k, v) in &r.decls {
                set(&mut out, k, v);
            }
        }
        out
    }
}

fn matches(chain: &[Compound], ancestors: &[&El], el: &El) -> bool {
    let Some((last, rest)) = chain.split_last() else {
        return false;
    };
    if !last.matches(el) {
        return false;
    }
    let mut up = ancestors.iter().rev();
    rest.iter().rev().all(|c| up.any(|a| c.matches(a)))
}

/// The index of the `}` closing the block opened at `open` (nested blocks
/// of `@media` included).
fn block_end(s: &str, open: usize) -> usize {
    let mut depth = 0;
    for (i, c) in s[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return open + i;
                }
            }
            _ => {}
        }
    }
    s.len()
}

fn strip_comments(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find("/*") {
        out.push_str(&rest[..i]);
        rest = rest[i + 2..]
            .find("*/")
            .map_or("", |e| &rest[i + 2 + e + 2..]);
    }
    out.push_str(rest);
    out.replace("<!--", "").replace("-->", "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shorthands_become_longhands() {
        let d = parse(
            "padding: 10px 18px; background: #0b5ed7 url(x.png) no-repeat; border-bottom: 1px solid #ddd; color: #FFF !important",
        );
        assert_eq!(get(&d, "padding-left"), Some("18px"));
        assert_eq!(get(&d, "padding-bottom"), Some("10px"));
        assert_eq!(get(&d, "background-color"), Some("#0b5ed7"));
        assert_eq!(get(&d, "background-image"), Some("url(x.png)"));
        assert_eq!(get(&d, "border-bottom-color"), Some("#ddd"));
        assert_eq!(get(&d, "color"), Some("#FFF"));
        let d = parse("background-image: url(data:image/png;base64,AAA); color: red");
        assert_eq!(get(&d, "color"), Some("red"));
    }

    #[test]
    fn rules_by_specificity_then_order() {
        let s = Sheet::from_html(
            "<head><style>/* x */ @media (prefers-color-scheme: dark) { .box { color: #fff } }
            .box { color: #333; background: #fff } td.label, .x { color: #6c757d }
            .box td { padding: 4px } a:hover { color: red } #total { font-weight: bold }</style></head>",
        );
        let table = El {
            tag: "table".into(),
            classes: vec!["box".into()],
            id: String::new(),
        };
        let td = El {
            tag: "td".into(),
            classes: vec!["label".into()],
            id: "total".into(),
        };
        let d = s.decls(&[&table], &td);
        assert_eq!(get(&d, "color"), Some("#6c757d"));
        assert_eq!(get(&d, "padding-top"), Some("4px"));
        assert_eq!(get(&d, "font-weight"), Some("bold"));
        assert_eq!(
            get(&s.decls(&[], &table), "color"),
            Some("#333"),
            "@media skipped"
        );
        assert_eq!(
            get(&s.decls(&[], &td), "padding-top"),
            None,
            "needs the .box ancestor"
        );
    }
}
