//! Proton's categories in the cache (M24): a category is a mailbox
//! (`kind = 'category'`) holding a copy of each mail in it, as a label.
//! A mail is in one; a tab is the inbox's mail in it.

use rusqlite::params_from_iter;
use rusqlite::types::Value;

use super::SqliteStore;
use crate::domain::search::Tab;

/// The mail `m` is in one of `n` categories (by name, lower case).
fn in_any(n: usize) -> String {
    format!(
        "EXISTS (SELECT 1 FROM messages x JOIN mailboxes b ON b.account = x.account
           AND b.path = x.mailbox AND b.kind = 'category'
         WHERE x.account = m.account AND x.message_id = m.message_id
           AND lower(b.name) IN ({}))",
        vec!["?"; n].join(", ")
    )
}

/// A tab as a condition on the mail `m`.
pub(super) fn tab(t: &Tab) -> (String, Vec<Value>) {
    match t {
        Tab::Is(c) => (in_any(1), vec![c.clone().into()]),
        Tab::NoneOf(cs) if cs.is_empty() => ("1".into(), Vec::new()),
        Tab::NoneOf(cs) => (
            format!("NOT {}", in_any(cs.len())),
            cs.iter().map(|c| c.clone().into()).collect(),
        ),
    }
}

/// A list row's category (`t`: the row, its newest mail), lower case.
pub(super) const ROW_CATEGORY: &str =
    "(SELECT lower(b.name) FROM messages x JOIN mailboxes b ON b.account = x.account
       AND b.path = x.mailbox AND b.kind = 'category'
     WHERE x.account = t.account AND x.message_id = t.message_id LIMIT 1)";

impl SqliteStore {
    /// Unread conversations of the mail matching `w` (on `m`) per tab.
    pub(super) fn unread_in(&self, w: &str, p: &[Value], t: &Tab) -> u32 {
        let (tw, tp) = tab(t);
        let mut all = p.to_vec();
        all.extend(tp);
        self.db
            .query_row(
                &format!(
                    "SELECT COUNT(DISTINCT m.account || char(31) || m.thread) FROM messages m
                     WHERE {w} AND m.seen = 0 AND {tw}"
                ),
                params_from_iter(all.iter()),
                |r| r.get(0),
            )
            .unwrap_or(0)
    }

    /// The paths of the account's category boxes holding a copy of the mail.
    pub(super) fn categories_of(&self, account: &str, message_id: &str) -> Vec<String> {
        let mut st = self
            .db
            .prepare_cached(
                "SELECT DISTINCT m.mailbox FROM messages m JOIN mailboxes b
                   ON b.account = m.account AND b.path = m.mailbox AND b.kind = 'category'
                 WHERE m.account = ?1 AND m.message_id = ?2",
            )
            .expect("categories");
        st.query_map([account, message_id], |r| r.get(0))
            .expect("categories")
            .filter_map(Result::ok)
            .collect()
    }
}
