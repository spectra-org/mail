//! The outbox: local changes and sends waiting for the server.

use rusqlite::params;

use super::{SqliteStore, json};
use crate::domain::draft::Op;
use crate::ports::store::Pending;

impl SqliteStore {
    pub(super) fn push_op(&mut self, account: &str, op: &Op) -> i64 {
        self.db
            .execute(
                "INSERT INTO outbox(account, op) VALUES (?1, ?2)",
                params![account, json(op)],
            )
            .expect("outbox");
        self.db.last_insert_rowid()
    }

    pub(super) fn pending(&self, account: &str) -> Vec<Pending> {
        let mut st = self
            .db
            .prepare_cached(
                "SELECT id, account, op, tries FROM outbox WHERE account = ?1 ORDER BY id",
            )
            .expect("outbox");
        st.query_map([account], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, u32>(3)?,
            ))
        })
        .expect("outbox")
        .filter_map(Result::ok)
        .filter_map(|(id, account, op, tries)| {
            Some(Pending {
                id,
                account,
                op: serde_json::from_str(&op).ok()?,
                tries,
            })
        })
        .collect()
    }

    pub(super) fn op_done(&mut self, id: i64) {
        self.db
            .execute("DELETE FROM outbox WHERE id = ?1", [id])
            .expect("outbox done");
    }

    pub(super) fn op_retry(&mut self, id: i64) {
        self.db
            .execute("UPDATE outbox SET tries = tries + 1 WHERE id = ?1", [id])
            .expect("outbox retry");
    }
}
