//! Drafts saved here before the server has them.

use rusqlite::params;

use super::SqliteStore;
use super::messages::{index_one, insert};
use crate::domain::message::{Envelope, parse};

impl SqliteStore {
    /// A draft saved here before the server has it: every older copy in
    /// `mailbox` goes, the new one gets a uid below 0 until the sync
    /// brings the server's (matched by Message-ID).
    pub(super) fn draft_insert(&mut self, e: &Envelope, raw: &[u8]) -> i64 {
        let tx = self.db.transaction().expect("tx");
        drop_rows(&tx, &e.account, &e.mailbox, &e.message_id);
        insert(&tx, &e.account, &e.mailbox, 0, e, Some(raw));
        let id = tx.last_insert_rowid();
        tx.execute("UPDATE messages SET uid = -id WHERE id = ?1", [id])
            .expect("draft uid");
        let body = parse(raw).map(|p| p.text).unwrap_or_default();
        index_one(&tx, id, e, &body);
        tx.commit().expect("commit");
        id
    }

    pub(super) fn drafts_of(&self, account: &str) -> Vec<String> {
        let mut st = self
            .db
            .prepare_cached(
                "SELECT DISTINCT m.message_id FROM messages m JOIN mailboxes b
                   ON b.account = m.account AND b.path = m.mailbox
                 WHERE m.account = ?1 AND b.role = 'drafts' AND m.message_id != ''",
            )
            .expect("draft ids");
        st.query_map([account], |r| r.get(0))
            .expect("draft ids")
            .filter_map(Result::ok)
            .collect()
    }

    pub(super) fn draft_delete(&mut self, account: &str, mailbox: &str, message_id: &str) {
        let tx = self.db.transaction().expect("tx");
        drop_rows(&tx, account, mailbox, message_id);
        tx.commit().expect("commit");
    }
}

fn drop_rows(tx: &rusqlite::Transaction<'_>, account: &str, mailbox: &str, message_id: &str) {
    tx.execute(
        "DELETE FROM fts WHERE rowid IN (SELECT id FROM messages WHERE account = ?1 AND mailbox = ?2 AND message_id = ?3)",
        params![account, mailbox, message_id],
    )
    .expect("draft fts");
    tx.execute(
        "DELETE FROM messages WHERE account = ?1 AND mailbox = ?2 AND message_id = ?3",
        params![account, mailbox, message_id],
    )
    .expect("draft rows");
}

impl SqliteStore {
    pub(super) fn contacts_like(&self, prefix: &str, limit: u32) -> Vec<(String, String)> {
        let p = prefix.trim().to_lowercase().replace(['%', '_'], "");
        if p.is_empty() {
            return Vec::new();
        }
        let mut st = self
            .db
            .prepare_cached(
                "SELECT max(name), addr, count(*) AS n FROM (
                   SELECT from_name AS name, from_addr AS addr FROM messages WHERE bulk = 0
                   UNION ALL
                   SELECT json_extract(j.value, '$[0]'), json_extract(j.value, '$[1]')
                     FROM messages, json_each(messages.to_json) AS j)
                 WHERE addr LIKE '%@%' AND (lower(addr) LIKE ?1 || '%' OR lower(name) LIKE ?1 || '%'
                   OR lower(name) LIKE '% ' || ?1 || '%')
                 GROUP BY lower(addr) ORDER BY n DESC LIMIT ?2",
            )
            .expect("contacts");
        st.query_map(params![p, limit], |r| {
            Ok((
                r.get::<_, Option<String>>(0)?.unwrap_or_default(),
                r.get::<_, String>(1)?,
            ))
        })
        .expect("contacts")
        .filter_map(Result::ok)
        .collect()
    }
}
