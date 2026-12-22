//! HTML to plain text: for snippets, search and HTML-only mail.

/// The text of an HTML document: tags dropped, block ends as line breaks,
/// entities decoded, `<style>`/`<script>`/`<head>` skipped.
pub fn from_html(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    let mut skip: Option<&str> = None;
    while let Some(i) = rest.find('<') {
        if skip.is_none() {
            out.push_str(&decode(&rest[..i]));
        }
        let tail = &rest[i..];
        let Some(end) = tail.find('>') else { break };
        let tag = tail[1..end].trim().to_ascii_lowercase();
        let name: String = tag
            .trim_start_matches('/')
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        match skip {
            Some(s) if tag.starts_with('/') && name == s => skip = None,
            Some(_) => {}
            None if matches!(name.as_str(), "style" | "script" | "head" | "title")
                && !tag.starts_with('/') =>
            {
                skip = Some(match name.as_str() {
                    "style" => "style",
                    "script" => "script",
                    "head" => "head",
                    _ => "title",
                })
            }
            None if matches!(
                name.as_str(),
                "br" | "p" | "div" | "tr" | "li" | "h1" | "h2" | "h3" | "table"
            ) && !out.ends_with('\n') =>
            {
                out.push('\n');
            }
            None => {}
        }
        rest = &tail[end + 1..];
    }
    if skip.is_none() {
        out.push_str(&decode(rest));
    }
    let lines: Vec<&str> = out.lines().map(str::trim).collect();
    let mut s = lines.join("\n");
    while s.contains("\n\n\n") {
        s = s.replace("\n\n\n", "\n\n");
    }
    s.trim().to_string()
}

fn decode(s: &str) -> String {
    if !s.contains('&') {
        return s.split_whitespace().collect::<Vec<_>>().join(" ")
            + if s.ends_with(char::is_whitespace) && !s.trim().is_empty() {
                " "
            } else {
                ""
            };
    }
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        let Some(end) = tail[..tail.len().min(10)].find(';') else {
            out.push('&');
            rest = &tail[1..];
            continue;
        };
        let ent = &tail[1..end];
        let c = match ent {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" | "#39" => Some('\''),
            "nbsp" => Some(' '),
            _ if ent.starts_with("#x") => u32::from_str_radix(&ent[2..], 16)
                .ok()
                .and_then(char::from_u32),
            _ if ent.starts_with('#') => ent[1..].parse().ok().and_then(char::from_u32),
            _ => None,
        };
        match c {
            Some(c) => out.push(c),
            None => out.push_str(&tail[..=end]),
        }
        rest = &tail[end + 1..];
    }
    out.push_str(rest);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_of_html() {
        let h = "<html><head><style>p{color:red}</style></head><body><p>Hi &amp; welcome</p><p>Line&nbsp;two<br>three</p><script>x()</script></body></html>";
        assert_eq!(from_html(h), "Hi & welcome\nLine two\nthree");
    }
}
