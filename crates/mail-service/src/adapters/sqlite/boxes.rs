//! Mailboxes and their sync state.

use rusqlite::{OptionalExtension, params};
use spectra_mail_core::model::{MailboxInfo, Role};

use super::SqliteStore;
use crate::domain::mailbox::{LabelKind, Mailbox, sort_key};
use crate::domain::sync::SyncState;

fn kind(s: &str) -> LabelKind {
    match s {
        "tag" => LabelKind::Tag,
        "category" => LabelKind::Category,
        _ => LabelKind::Folder,
    }
}

impl SqliteStore {
    pub(super) fn boxes(&self, account: Option<&str>) -> Vec<Mailbox> {
        let mut st = self
            .db
            .prepare_cached(
                "SELECT account, path, name, role, kind, selectable FROM mailboxes
                 WHERE ?1 IS NULL OR account = ?1",
            )
            .expect("mailboxes");
        let mut v: Vec<Mailbox> = st
            .query_map(params![account], |r| {
                Ok(Mailbox {
                    account: r.get(0)?,
                    path: r.get(1)?,
                    name: r.get(2)?,
                    role: Role::parse(&r.get::<_, String>(3)?).unwrap_or(Role::Custom),
                    kind: kind(&r.get::<_, String>(4)?),
                    selectable: r.get(5)?,
                })
            })
            .expect("mailboxes")
            .filter_map(Result::ok)
            .collect();
        v.sort_by_key(|m| (m.account.clone(), sort_key(m)));
        v
    }

    pub(super) fn put_boxes(&mut self, account: &str, boxes: &[Mailbox]) {
        let tx = self.db.transaction().expect("tx");
        {
            let mut up = tx
                .prepare_cached(
                    "INSERT INTO mailboxes(account, path, name, role, kind, selectable)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                     ON CONFLICT(account, path) DO UPDATE SET name = ?3, role = ?4, kind = ?5, selectable = ?6",
                )
                .expect("put");
            for b in boxes {
                up.execute(params![
                    account,
                    b.path,
                    b.name,
                    b.role.as_str(),
                    b.kind.as_str(),
                    b.selectable
                ])
                .expect("put mailbox");
            }
            let keep: Vec<&str> = boxes.iter().map(|b| b.path.as_str()).collect();
            let old: Vec<String> = tx
                .prepare("SELECT path FROM mailboxes WHERE account = ?1")
                .expect("old")
                .query_map([account], |r| r.get(0))
                .expect("old")
                .filter_map(Result::ok)
                .filter(|p: &String| !keep.contains(&p.as_str()))
                .collect();
            for p in old {
                tx.execute(
                    "DELETE FROM fts WHERE rowid IN (SELECT id FROM messages WHERE account = ?1 AND mailbox = ?2)",
                    params![account, p],
                )
                .expect("gone fts");
                tx.execute(
                    "DELETE FROM messages WHERE account = ?1 AND mailbox = ?2",
                    params![account, p],
                )
                .expect("gone messages");
                tx.execute(
                    "DELETE FROM mailboxes WHERE account = ?1 AND path = ?2",
                    params![account, p],
                )
                .expect("gone box");
            }
        }
        tx.commit().expect("commit");
    }

    pub(super) fn rename_box(
        &mut self,
        account: &str,
        from: &str,
        to: &str,
        sep: char,
        name: &str,
    ) {
        let below = format!("{from}{sep}");
        let tx = self.db.transaction().expect("tx");
        let moving: Vec<(String, String)> = tx
            .prepare("SELECT path, name FROM mailboxes WHERE account = ?1")
            .expect("rename")
            .query_map([account], |r| Ok((r.get(0)?, r.get(1)?)))
            .expect("rename")
            .filter_map(Result::ok)
            .filter(|(p, _): &(String, String)| p == from || p.starts_with(&below))
            .collect();
        let old_name = moving
            .iter()
            .find(|(p, _)| p == from)
            .map(|(_, n)| n.clone())
            .unwrap_or_default();
        for (p, n) in moving {
            let path = format!("{to}{}", &p[from.len()..]);
            // A child named by its whole path below the root (Proton) follows.
            let shown = if p == from {
                name.to_string()
            } else if let Some(rest) = n.strip_prefix(&format!("{old_name}/")) {
                format!("{name}/{rest}")
            } else {
                n
            };
            tx.execute(
                "UPDATE mailboxes SET path = ?3, name = ?4 WHERE account = ?1 AND path = ?2",
                params![account, p, path, shown],
            )
            .expect("rename box");
            tx.execute(
                "UPDATE messages SET mailbox = ?3 WHERE account = ?1 AND mailbox = ?2",
                params![account, p, path],
            )
            .expect("rename mail");
        }
        tx.commit().expect("commit");
    }

    pub(super) fn infos(&self) -> Vec<MailboxInfo> {
        let mut st = self
            .db
            .prepare_cached(
                "SELECT account, mailbox, COUNT(*), SUM(seen = 0) FROM messages GROUP BY account, mailbox",
            )
            .expect("counts");
        let counts: std::collections::HashMap<(String, String), (u32, u32)> = st
            .query_map([], |r| {
                Ok((
                    (r.get(0)?, r.get(1)?),
                    (r.get(2)?, r.get::<_, Option<u32>>(3)?.unwrap_or(0)),
                ))
            })
            .expect("counts")
            .filter_map(Result::ok)
            .collect();
        self.boxes(None)
            .into_iter()
            .filter(|b| b.selectable)
            .map(|b| {
                let (total, unread) = counts
                    .get(&(b.account.clone(), b.path.clone()))
                    .copied()
                    .unwrap_or((0, 0));
                MailboxInfo {
                    id: b.id(),
                    account: b.account,
                    path: b.path,
                    name: b.name,
                    role: b.role,
                    kind: b.kind.as_str().into(),
                    unread,
                    total,
                }
            })
            .collect()
    }

    pub(super) fn state(&self, account: &str, mailbox: &str) -> Option<SyncState> {
        self.db
            .query_row(
                "SELECT uidvalidity, uidnext, modseq FROM mailboxes
                 WHERE account = ?1 AND path = ?2 AND uidvalidity IS NOT NULL",
                params![account, mailbox],
                |r| {
                    Ok(SyncState {
                        uidvalidity: r.get(0)?,
                        uidnext: r.get(1)?,
                        modseq: r.get::<_, i64>(2)? as u64,
                    })
                },
            )
            .optional()
            .ok()
            .flatten()
    }

    pub(super) fn set_state(
        tx: &rusqlite::Transaction<'_>,
        account: &str,
        mailbox: &str,
        s: SyncState,
    ) {
        tx.execute(
            "UPDATE mailboxes SET uidvalidity = ?3, uidnext = ?4, modseq = ?5 WHERE account = ?1 AND path = ?2",
            params![account, mailbox, s.uidvalidity, s.uidnext, s.modseq as i64],
        )
        .expect("sync state");
    }
}
