//! The cache's tables. `user_version` says which shape a file has; an older
//! one is dropped and synced again (it is only a cache), except the outbox,
//! which is migrated (it holds unsent mail), 4's bodies, moved out, and 5,
//! kept (6 only adds an index).
//! Every step runs in one `BEGIN IMMEDIATE` transaction with the version bump
//! inside it and is idempotent: a second opener waits (busy timeout) and finds
//! the work done. A step that fails falls back to `rebuild` (cache dropped,
//! outbox and local-only drafts kept), so a bad cache never stops the service.

use rusqlite::Connection;

const VERSION: i64 = 6;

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
CREATE INDEX IF NOT EXISTS messages_msgid ON messages(account, message_id);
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

/// 4 → 5: the bodies out of the messages' rows (no resync). Each part
/// checks what is already there, so a half-migrated file finishes.
fn bodies_out(db: &Connection) -> rusqlite::Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS bodies(id INTEGER PRIMARY KEY, raw BLOB NOT NULL);",
    )?;
    if has_column(db, "messages", "raw")? {
        db.execute_batch(
            "INSERT OR IGNORE INTO bodies(id, raw) SELECT id, raw FROM messages WHERE raw IS NOT NULL;",
        )?;
    }
    if !has_column(db, "messages", "has_raw")? {
        db.execute_batch("ALTER TABLE messages ADD COLUMN has_raw INTEGER NOT NULL DEFAULT 0;")?;
    }
    if has_column(db, "messages", "raw")? {
        db.execute_batch(
            "UPDATE messages SET has_raw = 1 WHERE raw IS NOT NULL;
             ALTER TABLE messages DROP COLUMN raw;",
        )?;
    }
    Ok(())
}

fn has_column(db: &Connection, table: &str, column: &str) -> rusqlite::Result<bool> {
    let mut st = db.prepare(&format!("PRAGMA table_info({table})"))?;
    let mut names = st.query_map([], |r| r.get::<_, String>(1))?;
    Ok(names.any(|n| n.is_ok_and(|n| n == column)))
}

pub fn init(db: &Connection) -> rusqlite::Result<()> {
    // A second opener (a restart during an update) waits for the first.
    db.busy_timeout(std::time::Duration::from_secs(30))?;
    wal(db)?;
    db.pragma_update(None, "synchronous", "NORMAL")?;
    if version(db)? == VERSION {
        return Ok(());
    }
    if let Err(e) = in_tx(db, migrate) {
        eprintln!("mail: the cache's migration failed ({e}), building it again");
        in_tx(db, rebuild)?;
    }
    Ok(())
}

/// Switching the journal mode skips the busy handler and fails at once when
/// another opener holds the file: retry for as long as the busy timeout waits.
fn wal(db: &Connection) -> rusqlite::Result<()> {
    let give_up = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        let mode: rusqlite::Result<String> =
            db.pragma_update_and_check(None, "journal_mode", "WAL", |r| r.get(0));
        match mode {
            Err(rusqlite::Error::SqliteFailure(e, _))
                if matches!(
                    e.code,
                    rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked
                ) && std::time::Instant::now() < give_up =>
            {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            other => return other.map(|_| ()),
        }
    }
}

fn version(db: &Connection) -> rusqlite::Result<i64> {
    db.pragma_query_value(None, "user_version", |r| r.get(0))
}

/// `BEGIN IMMEDIATE`: the write lock first, so two openers never both
/// migrate; the step re-reads the version once it holds the lock.
fn in_tx(db: &Connection, step: fn(&Connection) -> rusqlite::Result<()>) -> rusqlite::Result<()> {
    db.execute_batch("BEGIN IMMEDIATE")?;
    let done = step(db).and_then(|()| db.execute_batch("COMMIT"));
    if done.is_err() {
        let _ = db.execute_batch("ROLLBACK");
    }
    done
}

fn migrate(db: &Connection) -> rusqlite::Result<()> {
    let v = version(db)?;
    if v == VERSION {
        return Ok(());
    }
    if v == 5 {
        // 6 adds only the message-id index (categories, M24): SCHEMA makes it.
    } else if v == 4 {
        bodies_out(db)?;
    } else {
        if v != 0 {
            db.execute_batch(DROP_CACHE)?;
        }
        // The outbox stays (it holds unsent mail); 1 had no due time.
        if v == 1 && !has_column(db, "outbox", "due")? {
            db.execute_batch("ALTER TABLE outbox ADD COLUMN due INTEGER NOT NULL DEFAULT 0")?;
        }
    }
    db.execute_batch(SCHEMA)?;
    db.pragma_update(None, "user_version", VERSION)
}

const DROP_CACHE: &str = "DROP TABLE IF EXISTS mailboxes; DROP TABLE IF EXISTS messages;
  DROP TABLE IF EXISTS fts; DROP TABLE IF EXISTS bodies;";

/// The last resort: everything but the outbox and the local-only drafts
/// (written here, not on the server yet: uid below 1) is dropped, and the
/// sync fills the cache again. A rescued draft's search entry is not rebuilt.
fn rebuild(db: &Connection) -> rusqlite::Result<()> {
    let _ = db.execute_batch("DROP TABLE IF EXISTS temp.rescued");
    let raw = if has_column(db, "messages", "raw").unwrap_or(false) {
        "raw"
    } else {
        "(SELECT raw FROM bodies WHERE bodies.id = messages.id)"
    };
    // Best effort: a file too broken to read its drafts loses them.
    let rescued = db
        .execute_batch(&format!(
            "CREATE TEMP TABLE rescued AS SELECT id, account, mailbox, uid, thread, message_id,
               in_reply_to, refs, from_name, from_addr, to_json, cc_json, subject, date, seen,
               flagged, answered, draft, size, attachments, snippet, {raw} AS raw
             FROM messages WHERE uid < 1 AND draft = 1"
        ))
        .is_ok();
    db.execute_batch(DROP_CACHE)?;
    if !has_column(db, "outbox", "due").unwrap_or(true) {
        db.execute_batch("ALTER TABLE outbox ADD COLUMN due INTEGER NOT NULL DEFAULT 0")?;
    }
    db.execute_batch(SCHEMA)?;
    if rescued {
        db.execute_batch(
            "INSERT INTO messages(id, account, mailbox, uid, thread, message_id, in_reply_to, refs,
               from_name, from_addr, to_json, cc_json, subject, date, seen, flagged, answered,
               draft, size, attachments, snippet, has_raw)
             SELECT id, account, mailbox, uid, thread, message_id, in_reply_to, refs, from_name,
               from_addr, to_json, cc_json, subject, date, seen, flagged, answered, draft, size,
               attachments, snippet, raw IS NOT NULL FROM rescued;
             INSERT INTO bodies(id, raw) SELECT id, raw FROM rescued WHERE raw IS NOT NULL;
             DROP TABLE rescued;",
        )?;
    }
    db.pragma_update(None, "user_version", VERSION)
}
