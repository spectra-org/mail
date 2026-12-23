//! Messages: one sync applied, threads, bodies, local flag changes and
//! moves, and their full-text index.

use rusqlite::{OptionalExtension, Row as SqlRow, params};

use super::{SqliteStore, json};
use crate::domain::message::{Address, Envelope, Flags, parse};
use crate::domain::sync::Changes;
use crate::domain::thread;
use crate::ports::store::Stored;

pub(super) const COLUMNS: &str = "id, account, mailbox, uid, thread, message_id, in_reply_to, refs,
    from_name, from_addr, to_json, cc_json, subject, date, seen, flagged, answered, draft, size,
    attachments, snippet, has_raw, bulk";

fn addrs(s: String) -> Vec<Address> {
    let v: Vec<(String, String)> = serde_json::from_str(&s).unwrap_or_default();
    v.into_iter()
        .map(|(name, addr)| Address { name, addr })
        .collect()
}

fn pairs(v: &[Address]) -> Vec<(&str, &str)> {
    v.iter()
        .map(|a| (a.name.as_str(), a.addr.as_str()))
        .collect()
}

pub(super) fn stored(r: &SqlRow<'_>) -> rusqlite::Result<Stored> {
    Ok(Stored {
        id: r.get(0)?,
        thread: r.get(4)?,
        has_raw: r.get(21)?,
        envelope: Envelope {
            account: r.get(1)?,
            mailbox: r.get(2)?,
            uid: r.get::<_, i64>(3)?.max(0) as u32,
            message_id: r.get(5)?,
            in_reply_to: r.get(6)?,
            references: serde_json::from_str(&r.get::<_, String>(7)?).unwrap_or_default(),
            from: Address {
                name: r.get(8)?,
                addr: r.get(9)?,
            },
            to: addrs(r.get(10)?),
            cc: addrs(r.get(11)?),
            subject: r.get(12)?,
            date: r.get(13)?,
            flags: Flags {
                seen: r.get(14)?,
                flagged: r.get(15)?,
                answered: r.get(16)?,
                draft: r.get(17)?,
            },
            size: r.get(18)?,
            attachments: r.get(19)?,
            snippet: r.get(20)?,
            bulk: r.get(22)?,
            thread_hint: None,
        },
    })
}

/// One message row; 0 when (account, mailbox, uid) is taken.
pub(super) fn insert(
    tx: &rusqlite::Transaction<'_>,
    account: &str,
    mailbox: &str,
    uid: i64,
    e: &Envelope,
    raw: Option<&[u8]>,
) -> usize {
    let n = tx.execute(
        "INSERT OR IGNORE INTO messages(account, mailbox, uid, thread, message_id, in_reply_to, refs,
           from_name, from_addr, to_json, cc_json, subject, date, seen, flagged, answered, draft,
           size, attachments, snippet, has_raw, bulk)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22)",
        params![
            account,
            mailbox,
            uid,
            thread::key(e),
            e.message_id,
            e.in_reply_to,
            json(&e.references),
            e.from.name,
            e.from.addr,
            json(&pairs(&e.to)),
            json(&pairs(&e.cc)),
            e.subject,
            e.date,
            e.flags.seen,
            e.flags.flagged,
            e.flags.answered,
            e.flags.draft,
            e.size,
            e.attachments,
            e.snippet,
            raw.is_some(),
            e.bulk
        ],
    )
    .expect("insert");
    if n > 0
        && let Some(raw) = raw
    {
        tx.execute(
            "INSERT OR REPLACE INTO bodies(id, raw) VALUES (?1, ?2)",
            params![tx.last_insert_rowid(), raw],
        )
        .expect("insert body");
    }
    n
}

pub(super) fn index_one(tx: &rusqlite::Transaction<'_>, id: i64, e: &Envelope, body: &str) {
    let rcpt: Vec<String> =
        e.to.iter()
            .chain(&e.cc)
            .map(|a| format!("{} {}", a.name, a.addr))
            .collect();
    tx.execute("DELETE FROM fts WHERE rowid = ?1", [id])
        .expect("fts delete");
    tx.execute(
        "INSERT INTO fts(rowid, sender, rcpt, subject, body) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            id,
            format!("{} {}", e.from.name, e.from.addr),
            rcpt.join(" "),
            e.subject,
            body
        ],
    )
    .expect("fts insert");
}

impl SqliteStore {
    pub(super) fn apply_changes(&mut self, account: &str, mailbox: &str, c: &Changes) -> Vec<i64> {
        // What the outbox still has to send wins over the server's older
        // word (else a read mail turns unread until the outbox ran).
        let pending: Vec<crate::domain::draft::Op> = self
            .pending(account)
            .into_iter()
            .map(|p| p.op)
            .filter(|op| match op {
                crate::domain::draft::Op::Flags { mailbox: m, .. }
                | crate::domain::draft::Op::Move { mailbox: m, .. } => m == mailbox,
                _ => false,
            })
            .collect();
        // A draft whose newer version waits in the outbox: the local copy wins.
        let saving: Vec<String> = self
            .pending(account)
            .into_iter()
            .filter_map(|p| match p.op {
                crate::domain::draft::Op::SaveDraft {
                    mailbox: m,
                    message_id,
                    ..
                } if m == mailbox => Some(message_id),
                _ => None,
            })
            .collect();
        // A label taken off here and not yet on the server: its copy stays gone.
        let untagging: Vec<String> = self
            .pending(account)
            .into_iter()
            .filter_map(|p| match p.op {
                crate::domain::draft::Op::Label {
                    tag,
                    on: false,
                    message_ids,
                    ..
                } if tag == mailbox => Some(message_ids),
                _ => None,
            })
            .flatten()
            .collect();
        let moving = |uid: u32| {
            pending.iter().any(|op| {
                matches!(op, crate::domain::draft::Op::Move { uids, .. } if uids.contains(&uid))
            })
        };
        let tx = self.db.transaction().expect("tx");
        let mut new = Vec::new();
        if c.reset {
            tx.execute(
                "DELETE FROM fts WHERE rowid IN (SELECT id FROM messages WHERE account = ?1 AND mailbox = ?2)",
                params![account, mailbox],
            )
            .expect("reset fts");
            tx.execute(
                "DELETE FROM messages WHERE account = ?1 AND mailbox = ?2 AND uid > 0",
                params![account, mailbox],
            )
            .expect("reset");
        }
        for uid in &c.removed {
            tx.execute(
                "DELETE FROM fts WHERE rowid IN (SELECT id FROM messages WHERE account = ?1 AND mailbox = ?2 AND uid = ?3)",
                params![account, mailbox, uid],
            )
            .expect("removed fts");
            tx.execute(
                "DELETE FROM messages WHERE account = ?1 AND mailbox = ?2 AND uid = ?3",
                params![account, mailbox, uid],
            )
            .expect("removed");
        }
        for (uid, f) in &c.flags {
            let mut f = *f;
            for op in &pending {
                if let crate::domain::draft::Op::Flags { uids, .. } = op
                    && uids.contains(uid)
                {
                    op.apply(&mut f);
                }
            }
            tx.execute(
                "UPDATE messages SET seen = ?4, flagged = ?5, answered = ?6, draft = ?7
                 WHERE account = ?1 AND mailbox = ?2 AND uid = ?3",
                params![
                    account, mailbox, uid, f.seen, f.flagged, f.answered, f.draft
                ],
            )
            .expect("flags");
        }
        for (e, raw) in &c.added {
            if moving(e.uid) || saving.contains(&e.message_id) || untagging.contains(&e.message_id)
            {
                continue;
            }
            let body = raw
                .as_deref()
                .and_then(parse)
                .map(|p| p.text)
                .unwrap_or_default();
            // A message moved here by us earlier (uid < 0) gets its real uid.
            let moved: Option<i64> = tx
                .query_row(
                    "SELECT id FROM messages WHERE account = ?1 AND mailbox = ?2 AND uid < 0 AND message_id = ?3",
                    params![account, mailbox, e.message_id],
                    |r| r.get(0),
                )
                .optional()
                .expect("moved");
            if let Some(id) = moved {
                tx.execute(
                    "UPDATE messages SET uid = ?2 WHERE id = ?1",
                    params![id, e.uid],
                )
                .expect("moved uid");
                continue;
            }
            let n = insert(&tx, account, mailbox, e.uid as i64, e, raw.as_deref());
            if n == 1 {
                let id = tx.last_insert_rowid();
                index_one(&tx, id, e, &body);
                new.push(id);
            }
        }
        Self::set_state(&tx, account, mailbox, c.state);
        tx.commit().expect("commit");
        new
    }

    pub(super) fn get(&self, id: i64) -> Option<Stored> {
        self.db
            .query_row(
                &format!("SELECT {COLUMNS} FROM messages WHERE id = ?1"),
                [id],
                stored,
            )
            .optional()
            .ok()
            .flatten()
    }

    pub(super) fn thread_of(&self, account: &str, thread: &str) -> Vec<Stored> {
        let mut st = self
            .db
            .prepare_cached(&format!(
                "SELECT {COLUMNS} FROM messages WHERE account = ?1 AND thread = ?2 ORDER BY date, id"
            ))
            .expect("thread");
        let all: Vec<Stored> = st
            .query_map(params![account, thread], stored)
            .expect("thread")
            .filter_map(Result::ok)
            .collect();
        // The same mail in a folder and its labels (Proton): once.
        let mut seen = std::collections::HashSet::new();
        all.into_iter()
            .filter(|m| seen.insert(m.envelope.message_id.clone()))
            .collect()
    }

    pub(super) fn raw_of(&self, id: i64) -> Option<Vec<u8>> {
        self.db
            .query_row("SELECT raw FROM bodies WHERE id = ?1", [id], |r| r.get(0))
            .optional()
            .ok()
            .flatten()
            .flatten()
    }

    pub(super) fn store_raw(&mut self, id: i64, raw: &[u8]) {
        let Some(m) = self.get(id) else { return };
        let p = parse(raw);
        let snippet = p
            .as_ref()
            .map(|p| crate::domain::message::parse::snippet(&p.text, 160))
            .unwrap_or_default();
        let attachments = p.as_ref().is_some_and(|p| !p.attachments.is_empty());
        let bulk = p.as_ref().is_some_and(|p| p.bulk);
        let tx = self.db.transaction().expect("tx");
        tx.execute(
            "UPDATE messages SET has_raw = 1, snippet = ?2, attachments = ?3, bulk = ?4 WHERE id = ?1",
            params![id, snippet, attachments, bulk],
        )
        .expect("raw");
        tx.execute(
            "INSERT OR REPLACE INTO bodies(id, raw) VALUES (?1, ?2)",
            params![id, raw],
        )
        .expect("raw");
        index_one(&tx, id, &m.envelope, &p.map(|p| p.text).unwrap_or_default());
        tx.commit().expect("commit");
    }

    pub(super) fn flags_local(&mut self, ids: &[i64], seen: Option<bool>, flagged: Option<bool>) {
        for id in ids {
            if let Some(s) = seen {
                self.db
                    .execute(
                        "UPDATE messages SET seen = ?2 WHERE id = ?1",
                        params![id, s],
                    )
                    .expect("seen");
            }
            if let Some(f) = flagged {
                self.db
                    .execute(
                        "UPDATE messages SET flagged = ?2 WHERE id = ?1",
                        params![id, f],
                    )
                    .expect("flagged");
            }
        }
    }

    pub(super) fn put_back(&mut self, ids: &[(i64, u32)], mailbox: &str) {
        for (id, uid) in ids {
            self.db
                .execute(
                    "UPDATE messages SET mailbox = ?2, uid = ?3 WHERE id = ?1",
                    params![id, mailbox, uid],
                )
                .expect("put back");
        }
    }

    pub(super) fn move_to(&mut self, ids: &[i64], to: &str) {
        for id in ids {
            self.db
                .execute(
                    "UPDATE messages SET mailbox = ?2, uid = -id WHERE id = ?1",
                    params![id, to],
                )
                .expect("move");
        }
    }
}
