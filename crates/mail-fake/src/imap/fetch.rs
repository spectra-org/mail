//! UID FETCH, STORE, SEARCH, MOVE, COPY and EXPUNGE.

use super::{Session, cmd};

fn flags(f: &[String]) -> String {
    format!("({})", f.join(" "))
}

impl Session {
    pub(super) fn uid(&mut self, tag: &str, args: &[String]) -> Vec<u8> {
        let Some(b) = self.selected.clone() else {
            return format!("{tag} BAD select first\r\n").into_bytes();
        };
        let sub = args
            .first()
            .map(|s| s.to_ascii_uppercase())
            .unwrap_or_default();
        let set = args.get(1).cloned().unwrap_or_default();
        let have: Vec<u32> = self.fake.store.lock().unwrap().boxes[&b]
            .msgs
            .iter()
            .map(|m| m.uid)
            .collect();
        let uids = cmd::uids(&set, &have);
        let ok = |s: &str| format!("{tag} OK {s}\r\n").into_bytes();
        match sub.as_str() {
            "FETCH" => {
                let items = args
                    .get(2)
                    .cloned()
                    .unwrap_or_default()
                    .to_ascii_uppercase();
                let since = args
                    .get(3)
                    .and_then(|m| cmd::list(m).get(1).and_then(|n| n.parse::<u64>().ok()));
                [self.fetch(&b, &uids, &items, since), ok("fetched")].concat()
            }
            "SEARCH" => {
                // Only `HEADER <field> <value>` narrows; anything else: all.
                let found: Vec<u32> = match args.get(1).map(|a| a.to_ascii_uppercase()) {
                    Some(h) if h == "HEADER" => {
                        let field = args.get(2).cloned().unwrap_or_default();
                        let value = args.get(3).cloned().unwrap_or_default();
                        let value = value.trim_matches('"');
                        self.fake.store.lock().unwrap().boxes[&b]
                            .msgs
                            .iter()
                            .filter(|m| header_has(&m.raw, &field, value))
                            .map(|m| m.uid)
                            .collect()
                    }
                    _ => have.clone(),
                };
                let line = format!(
                    "* SEARCH {}\r\n",
                    found
                        .iter()
                        .map(u32::to_string)
                        .collect::<Vec<_>>()
                        .join(" ")
                );
                [line.into_bytes(), ok("searched")].concat()
            }
            "STORE" => {
                let what = args
                    .get(2)
                    .cloned()
                    .unwrap_or_default()
                    .to_ascii_uppercase();
                let mode = what
                    .chars()
                    .next()
                    .filter(|c| *c == '+' || *c == '-')
                    .unwrap_or('=');
                let list = cmd::list(args.get(3).map(String::as_str).unwrap_or("()"));
                let touched = self
                    .fake
                    .store
                    .lock()
                    .unwrap()
                    .store(&b, &uids, mode, &list);
                self.fake.changed.notify_waiters();
                let mut out = Vec::new();
                if !what.ends_with(".SILENT") {
                    out = self.fetch(&b, &touched, "(UID FLAGS)", None);
                }
                [out, ok("stored")].concat()
            }
            "MOVE" | "COPY" => {
                let to = args.get(2).cloned().unwrap_or_default();
                // Bridge (Mail's patch) moves into or out of a category by
                // labelling only: the folder, or the category, stays.
                let cat = |n: &str| self.fake.gluon && n.starts_with("Categories/");
                let keep = sub == "COPY" || (cat(&to) != cat(&b));
                let seqs = self.seqs(&b, &uids);
                let mut st = self.fake.store.lock().unwrap();
                let raws = if cat(&to) {
                    st.raws(&b, &uids)
                } else {
                    Vec::new()
                };
                if st.move_to(&b, &uids, &to, keep) == 0 && !uids.is_empty() {
                    return format!("{tag} NO [TRYCREATE] no such mailbox\r\n").into_bytes();
                }
                if cat(&to) {
                    st.categorize(&to, &raws);
                }
                drop(st);
                self.fake.changed.notify_waiters();
                let mut out = Vec::new();
                if !keep {
                    for s in seqs.iter().rev() {
                        out.extend(format!("* {s} EXPUNGE\r\n").into_bytes());
                    }
                }
                [out, ok("done")].concat()
            }
            "EXPUNGE" => self.expunge(tag),
            _ => format!("{tag} BAD unknown UID command\r\n").into_bytes(),
        }
    }

    fn seqs(&self, b: &str, uids: &[u32]) -> Vec<usize> {
        let st = self.fake.store.lock().unwrap();
        st.boxes[b]
            .msgs
            .iter()
            .enumerate()
            .filter(|(_, m)| uids.contains(&m.uid))
            .map(|(i, _)| i + 1)
            .collect()
    }

    fn fetch(&mut self, b: &str, uids: &[u32], items: &str, since: Option<u64>) -> Vec<u8> {
        let mut st = self.fake.store.lock().unwrap();
        let condstore = self.fake.condstore;
        let bx = st.boxes.get_mut(b).expect("selected");
        let mut out = Vec::new();
        for (i, m) in bx.msgs.iter_mut().enumerate() {
            if !uids.contains(&m.uid) || since.is_some_and(|s| m.modseq <= s) {
                continue;
            }
            let full = items.contains("BODY[]")
                || items.contains("RFC822") && !items.contains("RFC822.SIZE");
            let peek = items.contains("BODY.PEEK[]");
            if full && !m.flags.iter().any(|f| f == "\\Seen") {
                m.flags.push("\\Seen".into());
            }
            let mut parts: Vec<Vec<u8>> = vec![format!("UID {}", m.uid).into_bytes()];
            if items.contains("FLAGS") {
                parts.push(format!("FLAGS {}", flags(&m.flags)).into_bytes());
            }
            if items.contains("RFC822.SIZE") {
                parts.push(format!("RFC822.SIZE {}", m.raw.len()).into_bytes());
            }
            if items.contains("INTERNALDATE") {
                parts.push(b"INTERNALDATE \"22-Dec-2026 09:00:00 +0000\"".to_vec());
            }
            if condstore && (items.contains("MODSEQ") || since.is_some()) {
                parts.push(format!("MODSEQ ({})", m.modseq).into_bytes());
            }
            if items.contains("BODY.PEEK[HEADER]") || items.contains("BODY[HEADER]") {
                let end = m
                    .raw
                    .windows(4)
                    .position(|w| w == b"\r\n\r\n")
                    .map(|p| p + 4)
                    .unwrap_or(m.raw.len());
                let h = &m.raw[..end];
                parts.push(
                    [
                        format!("BODY[HEADER] {{{}}}\r\n", h.len()).into_bytes(),
                        h.to_vec(),
                    ]
                    .concat(),
                );
            }
            if full || peek {
                parts.push(
                    [
                        format!("BODY[] {{{}}}\r\n", m.raw.len()).into_bytes(),
                        m.raw.clone(),
                    ]
                    .concat(),
                );
            }
            out.extend(format!("* {} FETCH (", i + 1).into_bytes());
            out.extend(parts.join(&b' '));
            out.extend(b")\r\n");
        }
        out
    }
}

/// Whether the header block has `field` with `value` in it (case aside).
fn header_has(raw: &[u8], field: &str, value: &str) -> bool {
    let text = String::from_utf8_lossy(raw);
    let head = text.split("\r\n\r\n").next().unwrap_or_default();
    let want = format!("{}:", field.to_ascii_lowercase());
    head.lines().any(|l| {
        l.to_ascii_lowercase().starts_with(&want)
            && l.to_lowercase().contains(&value.to_lowercase())
    })
}
