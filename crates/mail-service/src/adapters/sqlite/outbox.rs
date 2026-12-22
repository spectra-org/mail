//! The outbox: local changes and sends waiting for the server.

use rusqlite::params;

use super::{SqliteStore, json};
use crate::domain::draft::Op;
use crate::ports::store::Pending;

impl SqliteStore {
    pub(super) fn push_op(&mut self, account: &str, op: &Op, due: i64) -> i64 {
        self.db
            .execute(
                "INSERT INTO outbox(account, op, due) VALUES (?1, ?2, ?3)",
                params![account, json(op), due],
            )
            .expect("outbox");
        self.db.last_insert_rowid()
    }

    pub(super) fn pending(&self, account: &str) -> Vec<Pending> {
        let mut st = self
            .db
            .prepare_cached(
                "SELECT id, account, op, tries, due FROM outbox WHERE account = ?1 ORDER BY id",
            )
            .expect("outbox");
        st.query_map([account], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, u32>(3)?,
                r.get::<_, i64>(4)?,
            ))
        })
        .expect("outbox")
        .filter_map(Result::ok)
        .filter_map(|(id, account, op, tries, due)| {
            Some(Pending {
                id,
                account,
                op: serde_json::from_str(&op).ok()?,
                tries,
                due,
            })
        })
        .collect()
    }

    pub(super) fn op_done(&mut self, id: i64) {
        self.db
            .execute("DELETE FROM outbox WHERE id = ?1", [id])
            .expect("outbox done");
    }

    pub(super) fn op_cancel(&mut self, id: i64) -> bool {
        self.db
            .execute("DELETE FROM outbox WHERE id = ?1", [id])
            .expect("outbox cancel")
            > 0
    }

    pub(super) fn op_retry(&mut self, id: i64) {
        self.db
            .execute("UPDATE outbox SET tries = tries + 1 WHERE id = ?1", [id])
            .expect("outbox retry");
    }
}
