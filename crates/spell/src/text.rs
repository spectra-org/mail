//! The words of a text worth checking, with their place in UTF-16 code
//! units (what a QML TextEdit counts in).

/// A word and where it is: `start..end` in UTF-16 code units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word<'a> {
    pub start: u32,
    pub end: u32,
    pub text: &'a str,
}

/// Every word to check. Skipped: quoted lines (`>`), everything after a
/// signature line (`-- `), links, addresses and paths (a chunk with `://`,
/// `www.`, `@` or `/`), words with a digit, all-capital words (acronyms),
/// single letters.
pub fn words(text: &str) -> Vec<Word<'_>> {
    let mut out = Vec::new();
    let mut at16 = 0u32;
    for line in text.split_inclusive('\n') {
        let bare = line.trim_end_matches(['\n', '\r']);
        if bare == "-- " {
            break;
        }
        if !bare.trim_start().starts_with('>') {
            chunks(line, at16, &mut out);
        }
        at16 += utf16(line);
    }
    out
}

fn utf16(s: &str) -> u32 {
    s.chars().map(|c| c.len_utf16() as u32).sum()
}

/// The words of one line, split at white space into chunks first.
fn chunks<'a>(line: &'a str, base16: u32, out: &mut Vec<Word<'a>>) {
    let mut at16 = base16;
    let mut chunk_start: Option<(usize, u32)> = None;
    let flush = |from: Option<(usize, u32)>, to: usize, out: &mut Vec<Word<'a>>| {
        if let Some((b, s16)) = from {
            let c = &line[b..to];
            if !(c.contains("://") || c.contains('@') || c.contains('/') || c.starts_with("www.")) {
                split_words(c, s16, out);
            }
        }
    };
    for (i, ch) in line.char_indices() {
        if ch.is_whitespace() {
            flush(chunk_start.take(), i, out);
        } else if chunk_start.is_none() {
            chunk_start = Some((i, at16));
        }
        at16 += ch.len_utf16() as u32;
    }
    flush(chunk_start, line.len(), out);
}

fn inner(c: char) -> bool {
    c == '\'' || c == '’'
}

/// Runs of letters and digits, apostrophes inside a word kept ("don't").
fn split_words<'a>(chunk: &'a str, base16: u32, out: &mut Vec<Word<'a>>) {
    let chars: Vec<(usize, char)> = chunk.char_indices().collect();
    let mut i = 0;
    let mut at16 = base16;
    while i < chars.len() {
        let (b, c) = chars[i];
        if !c.is_alphanumeric() {
            at16 += c.len_utf16() as u32;
            i += 1;
            continue;
        }
        let start16 = at16;
        let mut j = i;
        let mut end = b;
        while j < chars.len() {
            let (bj, cj) = chars[j];
            let next_alnum = chars.get(j + 1).is_some_and(|n| n.1.is_alphanumeric());
            if cj.is_alphanumeric() || (inner(cj) && next_alnum) {
                at16 += cj.len_utf16() as u32;
                end = bj + cj.len_utf8();
                j += 1;
            } else {
                break;
            }
        }
        let w = &chunk[b..end];
        if worth(w) {
            out.push(Word {
                start: start16,
                end: at16,
                text: w,
            });
        }
        i = j;
    }
}

fn worth(w: &str) -> bool {
    let letters = w.chars().filter(|c| c.is_alphabetic()).count();
    letters >= 2
        && !w.chars().any(|c| c.is_numeric())
        && !w
            .chars()
            .filter(|c| c.is_alphabetic())
            .all(char::is_uppercase)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(t: &str) -> Vec<&str> {
        words(t).into_iter().map(|w| w.text).collect()
    }

    #[test]
    fn plain_words_with_apostrophes() {
        assert_eq!(
            texts("Hi Mira, I'll bring the documnets."),
            ["Hi", "Mira", "I'll", "bring", "the", "documnets"]
        );
    }

    #[test]
    fn links_addresses_numbers_and_acronyms_are_skipped() {
        assert_eq!(
            texts("see https://example.org/x or www.example.org, mail me@x.example, q4 PDF a"),
            ["see", "or", "mail"]
        );
    }

    #[test]
    fn quoted_lines_and_the_signature_are_skipped() {
        assert_eq!(
            texts("Yes.\n> Could you sned it?\n  > nested\nOk\n-- \nSam Smiht\n"),
            ["Yes", "Ok"]
        );
    }

    #[test]
    fn places_count_utf16_units() {
        // "😀" is two UTF-16 units, "ü" one.
        let w = words("😀 grüße wrold");
        assert_eq!((w[0].start, w[0].end, w[0].text), (3, 8, "grüße"));
        assert_eq!((w[1].start, w[1].end), (9, 14));
        let w = words("a\r\nzweite Zeile");
        assert_eq!((w[0].start, w[0].text), (3, "zweite"));
    }
}
