//! The search language (M5): `from:`, `to:`, `subject:`, `is:unread`,
//! `is:read`, `is:flagged`, `is:person`, `has:attachment` (`has:file`), `in:<role or mailbox>`,
//! `account:`, `after:`/`before:` (YYYY-MM-DD), `category:` (Proton's, M24) and plain words (all
//! must match: sender, recipients, subject, text).

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Query {
    pub words: Vec<String>,
    pub from: Vec<String>,
    pub to: Vec<String>,
    pub subject: Vec<String>,
    pub unread: Option<bool>,
    pub flagged: Option<bool>,
    pub attachment: Option<bool>,
    /// `is:person`: not from a list or a machine.
    pub person: Option<bool>,
    /// A role name or a mailbox path.
    pub in_: Option<String>,
    pub account: Option<String>,
    pub after: Option<i64>,
    pub before: Option<i64>,
    /// `category:<name>` (Proton's, M24).
    pub category: Option<Tab>,
}

/// Which of Proton's categories a mail is in. The Primary tab is the
/// mail in no shown category (Proton's app shows the hidden ones, the
/// legacy Forums and the uncategorised there), so the service turns
/// `Is("primary")` into `NoneOf` the other shown ones.
#[derive(Clone, Debug, PartialEq)]
pub enum Tab {
    Is(String),
    NoneOf(Vec<String>),
}

impl Tab {
    /// The tab as the view shows it: `shown` are the config's tabs.
    pub fn resolve(self, shown: &[&str]) -> Tab {
        match self {
            Tab::Is(c) if c == "primary" => Tab::NoneOf(
                shown
                    .iter()
                    .filter(|s| **s != "primary")
                    .map(|s| s.to_string())
                    .collect(),
            ),
            t => t,
        }
    }
}

/// Splits on spaces, keeping `"quoted words"` together.
fn tokens(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    for c in s.chars() {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Days since 1970-01-01 of a proleptic Gregorian date.
fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn date(s: &str) -> Option<i64> {
    let mut it = s.split('-').map(|p| p.parse::<i64>().ok());
    let (y, m, d) = (it.next()??, it.next()??, it.next()??);
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then(|| days(y, m, d) * 86400)
}

impl Query {
    pub fn parse(s: &str) -> Query {
        let mut q = Query::default();
        for t in tokens(s) {
            let Some((k, v)) = t.split_once(':').filter(|(_, v)| !v.is_empty()) else {
                q.words.push(t.to_lowercase());
                continue;
            };
            let v = v.to_lowercase();
            match k.to_ascii_lowercase().as_str() {
                "from" => q.from.push(v),
                "to" => q.to.push(v),
                "subject" => q.subject.push(v),
                "is" => match v.as_str() {
                    "unread" => q.unread = Some(true),
                    "read" => q.unread = Some(false),
                    "flagged" | "starred" => q.flagged = Some(true),
                    "person" => q.person = Some(true),
                    _ => q.words.push(t.to_lowercase()),
                },
                "has" if v.starts_with("attachment") || v.starts_with("file") => {
                    q.attachment = Some(true)
                }
                "in" => q.in_ = Some(v),
                "account" => q.account = Some(v),
                "after" => q.after = date(&v),
                "before" => q.before = date(&v),
                "category" => q.category = Some(Tab::Is(v)),
                _ => q.words.push(t.to_lowercase()),
            }
        }
        q
    }

    pub fn is_empty(&self) -> bool {
        *self == Query::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_language() {
        let q = Query::parse(
            "from:maya is:unread \"train tickets\" has:attachment in:inbox account:work after:2026-12-01 x:y",
        );
        assert_eq!(q.from, ["maya"]);
        assert_eq!(q.unread, Some(true));
        assert_eq!(q.words, ["train tickets", "x:y"]);
        assert_eq!(q.attachment, Some(true));
        assert_eq!(q.in_.as_deref(), Some("inbox"));
        assert_eq!(q.account.as_deref(), Some("work"));
        assert_eq!(q.after, Some(1_796_083_200));
        assert!(Query::parse("  ").is_empty());
        let q = Query::parse("category:Promotions");
        assert_eq!(q.category, Some(Tab::Is("promotions".into())));
        assert_eq!(
            Tab::Is("primary".into()).resolve(&["primary", "social", "promotions"]),
            Tab::NoneOf(vec!["social".into(), "promotions".into()])
        );
        assert_eq!(
            Tab::Is("updates".into()).resolve(&["primary"]),
            Tab::Is("updates".into())
        );
        // The quick filters' words.
        let q = Query::parse("is:person has:file is:starred");
        assert_eq!(
            (q.person, q.attachment, q.flagged),
            (Some(true), Some(true), Some(true))
        );
    }
}
