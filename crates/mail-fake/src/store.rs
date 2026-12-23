//! The fake's mailboxes.

use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct FakeMsg {
    pub uid: u32,
    pub flags: Vec<String>,
    pub raw: Vec<u8>,
    pub modseq: u64,
}

#[derive(Clone, Debug)]
pub struct FakeBox {
    /// SPECIAL-USE and other LIST attributes (`\Sent`).
    pub attrs: Vec<String>,
    pub uidvalidity: u32,
    pub uidnext: u32,
    pub msgs: Vec<FakeMsg>,
}

#[derive(Clone, Debug, Default)]
pub struct Store {
    pub boxes: BTreeMap<String, FakeBox>,
    pub modseq: u64,
    /// What SMTP accepted: (from, rcpt, raw).
    pub sent: Vec<(String, Vec<String>, Vec<u8>)>,
}

impl Store {
    /// INBOX, Sent, Drafts, Trash, Junk, Archive.
    pub fn standard() -> Store {
        let mut s = Store::default();
        for (name, attr) in [
            ("INBOX", ""),
            ("Sent", "\\Sent"),
            ("Drafts", "\\Drafts"),
            ("Trash", "\\Trash"),
            ("Junk", "\\Junk"),
            ("Archive", "\\Archive"),
        ] {
            s.add_box(name, attr);
        }
        s
    }

    pub fn add_box(&mut self, name: &str, attr: &str) {
        let uidvalidity = 1000 + self.boxes.len() as u32;
        self.boxes.entry(name.into()).or_insert(FakeBox {
            attrs: if attr.is_empty() {
                vec![]
            } else {
                vec![attr.into()]
            },
            uidvalidity,
            uidnext: 1,
            msgs: Vec::new(),
        });
    }

    /// Renames a mailbox and everything below it (`name/…`).
    pub fn rename_box(&mut self, from: &str, to: &str) {
        let below = format!("{from}/");
        let moving: Vec<String> = self
            .boxes
            .keys()
            .filter(|k| *k == from || k.starts_with(&below))
            .cloned()
            .collect();
        for k in moving {
            let b = self.boxes.remove(&k).expect("box");
            self.boxes.insert(format!("{to}{}", &k[from.len()..]), b);
        }
    }

    /// Deletes a mailbox (and, `children`, everything below it).
    pub fn delete_box(&mut self, name: &str, children: bool) {
        let below = format!("{name}/");
        self.boxes
            .retain(|k, _| k != name && !(children && k.starts_with(&below)));
    }

    pub fn append(&mut self, mailbox: &str, raw: &[u8], flags: &[&str]) -> u32 {
        self.modseq += 1;
        let modseq = self.modseq;
        let b = self.boxes.get_mut(mailbox).expect("no such fake mailbox");
        let uid = b.uidnext;
        b.uidnext += 1;
        b.msgs.push(FakeMsg {
            uid,
            flags: flags.iter().map(|f| f.to_string()).collect(),
            raw: raw.to_vec(),
            modseq,
        });
        uid
    }

    /// Changes flags (`+`, `-` or replace) of uids; returns the touched.
    pub fn store(&mut self, mailbox: &str, uids: &[u32], mode: char, flags: &[String]) -> Vec<u32> {
        self.modseq += 1;
        let modseq = self.modseq;
        let Some(b) = self.boxes.get_mut(mailbox) else {
            return vec![];
        };
        let mut out = Vec::new();
        for m in b.msgs.iter_mut().filter(|m| uids.contains(&m.uid)) {
            match mode {
                '+' => {
                    for f in flags {
                        if !m.flags.iter().any(|x| x.eq_ignore_ascii_case(f)) {
                            m.flags.push(f.clone());
                        }
                    }
                }
                '-' => m
                    .flags
                    .retain(|x| !flags.iter().any(|f| f.eq_ignore_ascii_case(x))),
                _ => m.flags = flags.to_vec(),
            }
            m.modseq = modseq;
            out.push(m.uid);
        }
        out
    }

    /// Moves uids to another mailbox (new uids there); returns how many.
    pub fn move_to(&mut self, from: &str, uids: &[u32], to: &str, keep: bool) -> usize {
        let moving: Vec<FakeMsg> = match self.boxes.get_mut(from) {
            Some(b) => {
                let m: Vec<FakeMsg> = b
                    .msgs
                    .iter()
                    .filter(|m| uids.contains(&m.uid))
                    .cloned()
                    .collect();
                if !keep {
                    b.msgs.retain(|m| !uids.contains(&m.uid));
                }
                m
            }
            None => return 0,
        };
        if !self.boxes.contains_key(to) {
            return 0;
        }
        for m in &moving {
            let f: Vec<&str> = m.flags.iter().map(String::as_str).collect();
            self.append(to, &m.raw, &f);
        }
        moving.len()
    }

    pub fn expunge(&mut self, mailbox: &str) -> Vec<u32> {
        let Some(b) = self.boxes.get_mut(mailbox) else {
            return vec![];
        };
        let gone: Vec<u32> = b
            .msgs
            .iter()
            .filter(|m| m.flags.iter().any(|f| f.eq_ignore_ascii_case("\\Deleted")))
            .map(|m| m.uid)
            .collect();
        b.msgs.retain(|m| !gone.contains(&m.uid));
        gone
    }

    /// Proton's categories (Bridge's `Categories/*`, Mail's patch): a mail
    /// is in one; copying it into one takes it out of the others, as
    /// Proton's server does.
    pub fn categorize(&mut self, to: &str, raws: &[Vec<u8>]) {
        let ids: Vec<String> = raws.iter().filter_map(|r| message_id(r)).collect();
        for (name, b) in self.boxes.iter_mut() {
            if name.starts_with("Categories/") && name != to {
                b.msgs
                    .retain(|m| message_id(&m.raw).is_none_or(|i| !ids.contains(&i)));
            }
        }
    }

    /// The raw mails of `uids` in `mailbox`.
    pub fn raws(&self, mailbox: &str, uids: &[u32]) -> Vec<Vec<u8>> {
        self.boxes.get(mailbox).map_or_else(Vec::new, |b| {
            b.msgs
                .iter()
                .filter(|m| uids.contains(&m.uid))
                .map(|m| m.raw.clone())
                .collect()
        })
    }
}

/// A raw mail's Message-ID header value.
pub fn message_id(raw: &[u8]) -> Option<String> {
    let head = String::from_utf8_lossy(raw);
    head.lines().take_while(|l| !l.is_empty()).find_map(|l| {
        let (k, v) = l.split_once(':')?;
        k.eq_ignore_ascii_case("message-id")
            .then(|| v.trim().to_string())
    })
}
