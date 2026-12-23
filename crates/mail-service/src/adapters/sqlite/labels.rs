//! Labels in the cache (M16): a label is a tag mailbox holding a copy of
//! the mail (same Message-ID).

use rusqlite::params;

use super::SqliteStore;

/// Every column of a message but its id, to copy one into a label.
const COPY: &str = "account, mailbox, uid, thread, message_id, in_reply_to, refs, from_name,
    from_addr, to_json, cc_json, subject, date, seen, flagged, answered, draft, size,
    attachments, snippet, has_raw, bulk";

/// A conversation's labels as one column of the list (`t`: the row),
/// paths joined by the unit separator. Through the thread index: joined
/// to the mailboxes, SQLite walks every mail of the account per row.
pub(super) const ROW_LABELS: &str =
    "(SELECT group_concat(p, char(31)) FROM (SELECT DISTINCT x.mailbox AS p
    FROM messages x INDEXED BY messages_thread WHERE x.account = t.account AND x.thread = t.thread
    AND x.mailbox IN (SELECT b.path FROM mailboxes b WHERE b.account = t.account AND b.kind = 'tag')
    ORDER BY p))";

impl SqliteStore {
    pub(super) fn tags_of(&self, account: &str, message_id: &str) -> Vec<String> {
        let mut st = self
            .db
            .prepare_cached(
                "SELECT DISTINCT m.mailbox FROM messages m JOIN mailboxes b
                   ON b.account = m.account AND b.path = m.mailbox AND b.kind = 'tag'
                 WHERE m.account = ?1 AND m.message_id = ?2 ORDER BY m.mailbox",
            )
            .expect("tags");
        st.query_map([account, message_id], |r| r.get(0))
            .expect("tags")
            .filter_map(Result::ok)
            .collect()
    }

    /// On: a local copy of each message in `tag` (a negative uid until the
    /// server's copy arrives, as a move's); off: the tag's copies go.
    pub(super) fn tag_local(&mut self, ids: &[i64], tag: &str, on: bool) {
        let tx = self.db.transaction().expect("tx");
        for id in ids {
            let Ok((account, message_id)) = tx.query_row(
                "SELECT account, message_id FROM messages WHERE id = ?1",
                [id],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
            ) else {
                continue;
            };
            if !on {
                tx.execute(
                    "DELETE FROM fts WHERE rowid IN (SELECT id FROM messages WHERE account = ?1 AND mailbox = ?2 AND message_id = ?3)",
                    params![account, tag, message_id],
                )
                .expect("untag fts");
                tx.execute(
                    "DELETE FROM messages WHERE account = ?1 AND mailbox = ?2 AND message_id = ?3",
                    params![account, tag, message_id],
                )
                .expect("untag");
                continue;
            }
            let there: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM messages WHERE account = ?1 AND mailbox = ?2 AND message_id = ?3)",
                    params![account, tag, message_id],
                    |r| r.get(0),
                )
                .expect("tagged");
            if there {
                continue;
            }
            let cols = COPY.replace("mailbox, uid,", "?2, -1 - (SELECT MAX(id) FROM messages),");
            tx.execute(
                &format!("INSERT INTO messages({COPY}) SELECT {cols} FROM messages WHERE id = ?1"),
                params![id, tag],
            )
            .expect("tag");
            let copy = tx.last_insert_rowid();
            tx.execute("UPDATE messages SET uid = -id WHERE id = ?1", [copy])
                .expect("tag uid");
            tx.execute(
                "INSERT OR REPLACE INTO bodies(id, raw) SELECT ?2, raw FROM bodies WHERE id = ?1",
                params![id, copy],
            )
            .expect("tag body");
        }
        tx.commit().expect("commit");
    }
}
