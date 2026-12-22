//! IMAP command lines into tokens; UID sets.

/// Splits a command: atoms (brackets kept: `BODY.PEEK[HEADER]`),
/// "quoted" strings unquoted, (lists) kept whole with their parens.
pub fn tokens(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let (mut depth, mut brackets, mut quoted) = (0, 0, false);
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if quoted => {
                if let Some(n) = chars.next() {
                    cur.push(n);
                }
            }
            '"' if depth == 0 && brackets == 0 => {
                quoted = !quoted;
                if !quoted {
                    out.push(std::mem::take(&mut cur));
                }
            }
            ' ' if !quoted && depth == 0 && brackets == 0 => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => {
                match c {
                    '(' if !quoted => depth += 1,
                    ')' if !quoted => depth -= 1,
                    '[' if !quoted => brackets += 1,
                    ']' if !quoted => brackets -= 1,
                    _ => {}
                }
                cur.push(c);
            }
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// A UID set (`1:5,7,9:*`) against the uids there are.
pub fn uids(set: &str, have: &[u32]) -> Vec<u32> {
    let max = have.iter().copied().max().unwrap_or(0);
    let mut out = Vec::new();
    for part in set.split(',') {
        let (a, b) = part.split_once(':').unwrap_or((part, part));
        let n = |s: &str| {
            if s == "*" {
                max
            } else {
                s.parse().unwrap_or(0)
            }
        };
        let (a, b) = (n(a), n(b));
        let (lo, hi) = (a.min(b), a.max(b));
        // `n:*` with n above every uid still means the last one (RFC 3501).
        let lo = if b == max && a > max && part.ends_with('*') {
            max
        } else {
            lo
        };
        out.extend(have.iter().copied().filter(|u| (lo..=hi).contains(u)));
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// `(a b c)` → [a, b, c].
pub fn list(s: &str) -> Vec<String> {
    tokens(s.trim_start_matches('(').trim_end_matches(')'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits() {
        assert_eq!(
            tokens("a1 UID FETCH 1:* (UID FLAGS BODY.PEEK[HEADER.FIELDS (A B)]) (CHANGEDSINCE 3)"),
            [
                "a1",
                "UID",
                "FETCH",
                "1:*",
                "(UID FLAGS BODY.PEEK[HEADER.FIELDS (A B)])",
                "(CHANGEDSINCE 3)"
            ]
        );
        assert_eq!(
            tokens("a LOGIN \"me@x\" \"p \\\"w\""),
            ["a", "LOGIN", "me@x", "p \"w"]
        );
        assert_eq!(uids("2:*", &[1, 2, 5]), [2, 5]);
        assert_eq!(uids("9:*", &[1, 2, 5]), [5]);
        assert_eq!(uids("1,5", &[1, 2, 5]), [1, 5]);
    }
}
