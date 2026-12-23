//! The cache's tables. `user_version` says which shape a file has; an older
//! one is dropped and synced again (it is only a cache), except the outbox,
//! which is migrated (it holds unsent mail), and 4's bodies, moved out.

use rusqlite::Connection;

const VERSION: i64 = 5;

/// Raw bodies live in their own table: in a message's row SQLite read
/// every cached body to reach the columns after it, so the list grew
/// with the bodies' size.
const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS mailboxes(
  account TEXT NOT NULL, path TEXT NOT NULL, name TEXT NOT NULL,
  role TEXT NOT NULL, kind TEXT NOT NULL, selectable INTEGER NOT NULL,
  uidvalidity INTEGER, uidnext INTEGER, modseq INTEGER,
  PRIMARY KEY(account, path));
CREATE TABLE IF NOT EXISTS messages(
  id INTEGER PRIMARY KEY, account TEXT NOT NULL, mailbox TEXT NOT NULL,
  uid INTEGER NOT NULL, thread TEXT NOT NULL, message_id TEXT NOT NULL,
  in_reply_to TEXT, refs TEXT NOT NULL, from_name TEXT NOT NULL,
  from_addr TEXT NOT NULL, to_json TEXT NOT NULL, cc_json TEXT NOT NULL,
  subject TEXT NOT NULL, date INTEGER NOT NULL, seen INTEGER NOT NULL,
  flagged INTEGER NOT NULL, answered INTEGER NOT NULL, draft INTEGER NOT NULL,
  size INTEGER NOT NULL, attachments INTEGER NOT NULL, snippet TEXT NOT NULL,
  bulk INTEGER NOT NULL DEFAULT 0, has_raw INTEGER NOT NULL DEFAULT 0,
  UNIQUE(account, mailbox, uid));
CREATE INDEX IF NOT EXISTS messages_thread ON messages(account, thread);
CREATE INDEX IF NOT EXISTS messages_date ON messages(date DESC);
CREATE INDEX IF NOT EXISTS messages_box ON messages(account, mailbox);
CREATE TABLE IF NOT EXISTS bodies(id INTEGER PRIMARY KEY, raw BLOB NOT NULL);
CREATE TRIGGER IF NOT EXISTS messages_gone AFTER DELETE ON messages
  BEGIN DELETE FROM bodies WHERE id = old.id; END;
CREATE VIRTUAL TABLE IF NOT EXISTS fts USING fts5(
  sender, rcpt, subject, body, content='', contentless_delete=1,
  tokenize='unicode61 remove_diacritics 2');
CREATE TABLE IF NOT EXISTS outbox(
  id INTEGER PRIMARY KEY, account TEXT NOT NULL, op TEXT NOT NULL,
  tries INTEGER NOT NULL DEFAULT 0, due INTEGER NOT NULL DEFAULT 0);
";

/// 4 → 5: the bodies out of the messages' rows (no resync).
const BODIES_OUT: &str = "
CREATE TABLE bodies(id INTEGER PRIMARY KEY, raw BLOB NOT NULL);
INSERT INTO bodies(id, raw) SELECT id, raw FROM messages WHERE raw IS NOT NULL;
ALTER TABLE messages ADD COLUMN has_raw INTEGER NOT NULL DEFAULT 0;
UPDATE messages SET has_raw = 1 WHERE raw IS NOT NULL;
ALTER TABLE messages DROP COLUMN raw;
";

pub fn init(db: &Connection) -> rusqlite::Result<()> {
    db.pragma_update(None, "journal_mode", "WAL")?;
    db.pragma_update(None, "synchronous", "NORMAL")?;
    let v: i64 = db.pragma_query_value(None, "user_version", |r| r.get(0))?;
    if v == VERSION {
        return Ok(());
    }
    if v == 4 {
        db.execute_batch(&format!("BEGIN; {BODIES_OUT} {SCHEMA} COMMIT;"))?;
        return db.pragma_update(None, "user_version", VERSION);
    }
    if v != 0 {
        db.execute_batch(
            "DROP TABLE IF EXISTS mailboxes; DROP TABLE IF EXISTS messages;
             DROP TABLE IF EXISTS fts; DROP TABLE IF EXISTS bodies;",
        )?;
    }
    // The outbox stays (it holds unsent mail); 1 had no due time.
    if v == 1 {
        db.execute_batch("ALTER TABLE outbox ADD COLUMN due INTEGER NOT NULL DEFAULT 0")?;
    }
    db.execute_batch(SCHEMA)?;
    db.pragma_update(None, "user_version", VERSION)
}
