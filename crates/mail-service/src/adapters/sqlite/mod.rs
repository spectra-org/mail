//! MailStore and SearchIndex in SQLite (M5): `<state>/mail/cache.db`, WAL;
//! envelopes, flags, threads, sync state, raw bodies (the last
//! `bodies_days`), an FTS5 index and the outbox. Only the service opens it.

mod boxes;
mod categories;
mod drafts;
mod labels;
mod messages;
mod outbox;
mod rows;
mod schema;

#[cfg(test)]
mod tests;

use std::path::Path;

use rusqlite::Connection;

pub struct SqliteStore {
    db: Connection,
}

impl SqliteStore {
    pub fn open(path: &Path) -> anyhow::Result<SqliteStore> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        let db = Connection::open(path)?;
        // The cache holds mail: only its owner reads it.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
        }
        schema::init(&db)?;
        Ok(SqliteStore { db })
    }

    pub fn memory() -> SqliteStore {
        let db = Connection::open_in_memory().expect("sqlite in memory");
        schema::init(&db).expect("schema");
        SqliteStore { db }
    }
}

fn json<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_string(v).unwrap_or_default()
}
