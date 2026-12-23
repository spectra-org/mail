//! A view and a query as SQL: list rows (one er conversation, its newest
//! mail), counts, full-text matches; and the MailStore glue.

use rusqlite::params_from_iter;
use rusqlite::types::Value;
use spectra_mail_core::model::{MailboxInfo, Row};

use super::SqliteStore;
use super::categories::{ROW_CATEGORY, tab};
use super::labels::ROW_LABELS;
use super::messages::{COLUMNS, stored};
use crate::domain::draft::Op;
use crate::domain::mailbox::{Mailbox, Role};
use crate::domain::message::{Envelope, Flags};
use crate::domain::search::{Query, Tab};
use crate::domain::sync::{Changes, SyncState};
use crate::domain::view::View;
use crate::ports::index::SearchIndex;
use crate::ports::store::{MailStore, Pending, Stored};

/// Unified views look at folders only: a mail shows once, not again in
/// its labels (Proton) or All Mail.
const FOLDERS: &str =
    "EXISTS (SELECT 1 FROM mailboxes b WHERE b.account = m.account AND b.path = m.mailbox
    AND b.kind = 'folder' AND b.role NOT IN ('all', 'starred'))";
const HIDDEN: &str =
    "NOT EXISTS (SELECT 1 FROM mailboxes b WHERE b.account = m.account AND b.path = m.mailbox
    AND b.role IN ('trash', 'spam'))";

fn role_is(role: &str) -> String {
    format!(
        "EXISTS (SELECT 1 FROM mailboxes b WHERE b.account = m.account AND b.path = m.mailbox AND b.role = '{role}')"
    )
}

/// FTS5 MATCH text: every word as a quoted prefix.
fn fts(words: &[String]) -> String {
    words
        .iter()
        .map(|w| format!("\"{}\"*", w.replace('"', "")))
        .collect::<Vec<_>>()
        .join(" AND ")
}

fn filter(view: &View, q: &Query) -> (String, Vec<Value>) {
    let mut w: Vec<String> = Vec::new();
    let mut p: Vec<Value> = Vec::new();
    match view {
        View::Unified(r) => w.push(role_is(r.as_str())),
        View::Unread => {
            w.push(role_is("inbox"));
            w.push("m.seen = 0".into());
        }
        View::Flagged => {
            w.push(FOLDERS.into());
            w.push(HIDDEN.into());
            w.push("m.flagged = 1".into());
        }
        View::Smart(s) => {
            w.push(FOLDERS.into());
            if s.in_.is_none() {
                w.push(HIDDEN.into());
            }
            let (sw, sp) = query(s);
            w.extend(sw);
            p.extend(sp);
        }
        View::Mailbox { account, path } => {
            w.push("m.account = ? AND m.mailbox = ?".into());
            p.push(account.clone().into());
            p.push(path.clone().into());
        }
    }
    let (qw, qp) = query(q);
    w.extend(qw);
    p.extend(qp);
    let sql = if w.is_empty() {
        "1".into()
    } else {
        w.join(" AND ")
    };
    (sql, p)
}

fn query(q: &Query) -> (Vec<String>, Vec<Value>) {
    let mut w = Vec::new();
    let mut p: Vec<Value> = Vec::new();
    let like = |s: &String| Value::from(format!("%{s}%"));
    // A mail has one sender: several `from:` are any of them (M19's Search
    // from a contact's every address).
    if !q.from.is_empty() {
        let one = "(lower(m.from_name) LIKE ? OR lower(m.from_addr) LIKE ?)";
        w.push(format!("({})", vec![one; q.from.len()].join(" OR ")));
        for f in &q.from {
            p.extend([like(f), like(f)]);
        }
    }
    for t in &q.to {
        w.push("(lower(m.to_json) LIKE ? OR lower(m.cc_json) LIKE ?)".to_string());
        p.extend([like(t), like(t)]);
    }
    for s in &q.subject {
        w.push("lower(m.subject) LIKE ?".to_string());
        p.push(like(s));
    }
    if let Some(u) = q.unread {
        w.push(format!("m.seen = {}", i32::from(!u)));
    }
    if let Some(f) = q.flagged {
        w.push(format!("m.flagged = {}", i32::from(f)));
    }
    if q.attachment == Some(true) {
        w.push("m.attachments = 1".into());
    }
    if let Some(p) = q.person {
        w.push(format!("m.bulk = {}", i32::from(!p)));
    }
    if let Some(i) = &q.in_ {
        match Role::parse(i) {
            Some(r) => w.push(role_is(r.as_str())),
            None => {
                w.push("lower(m.mailbox) = ?".into());
                p.push(i.clone().into());
            }
        }
    }
    if let Some(a) = &q.account {
        w.push("lower(m.account) = ?".into());
        p.push(a.clone().into());
    }
    if let Some(t) = q.after {
        w.push(format!("m.date >= {t}"));
    }
    if let Some(t) = q.before {
        w.push(format!("m.date < {t}"));
    }
    if let Some(t) = &q.category {
        let (tw, tp) = tab(t);
        w.push(tw);
        p.extend(tp);
    }
    if !q.words.is_empty() {
        w.push("m.id IN (SELECT rowid FROM fts WHERE fts MATCH ?)".into());
        p.push(fts(&q.words).into());
    }
    (w, p)
}

/// The list's page: each conversation's newest mail (`inner` numbers a
/// conversation's mail), the view's total on every row (one pass, not a
/// second count), then the labels of the page's rows only (as a column of
/// the whole view they were looked up for every conversation).
fn list_sql(inner: &str) -> String {
    format!(
        "WITH t AS MATERIALIZED (SELECT c.*, COUNT(*) OVER () AS total FROM ({inner}) c
           WHERE rn = 1 ORDER BY date DESC, id DESC LIMIT ? OFFSET ?)
         SELECT t.*, {ROW_LABELS} AS labels, {ROW_CATEGORY} AS category FROM t
         ORDER BY date DESC, id DESC"
    )
}

impl SqliteStore {
    fn list(&self, view: &View, q: &Query, offset: u32, limit: u32) -> (Vec<Row>, u32) {
        let (w, mut p) = filter(view, q);
        let inner = format!(
            "SELECT {COLUMNS},
               ROW_NUMBER() OVER (PARTITION BY account, thread ORDER BY date DESC, id DESC) AS rn,
               COUNT(*) OVER (PARTITION BY account, thread) AS cnt,
               MAX(seen = 0) OVER (PARTITION BY account, thread) AS anyunread,
               MAX(flagged) OVER (PARTITION BY account, thread) AS anyflag,
               MAX(draft) OVER (PARTITION BY account, thread) AS anydraft
             FROM messages m WHERE {w}"
        );
        p.push(Value::from(i64::from(if limit == 0 {
            100
        } else {
            limit.min(500)
        })));
        p.push(Value::from(i64::from(offset)));
        let mut st = self.db.prepare(&list_sql(&inner)).expect("rows");
        let mut total = 0;
        let rows: Vec<Row> = st
            .query_map(params_from_iter(p.iter()), |r| {
                total = r.get("total")?;
                let s = stored(r)?;
                let e = s.envelope;
                let labels = r
                    .get::<_, Option<String>>("labels")?
                    .unwrap_or_default()
                    .split('\u{1f}')
                    .filter(|p| !p.is_empty())
                    .map(|p| format!("{}/{p}", e.account))
                    .collect();
                let category = r.get::<_, Option<String>>("category")?.unwrap_or_default();
                Ok(Row {
                    labels,
                    category,
                    id: format!("{}:{}", e.account, s.id),
                    account: e.account,
                    thread: s.thread,
                    from_name: e.from.shown(),
                    from_addr: e.from.addr,
                    subject: e.subject,
                    snippet: e.snippet,
                    date: e.date,
                    unread: r.get::<_, bool>("anyunread")?,
                    flagged: r.get::<_, bool>("anyflag")?,
                    attachments: e.attachments,
                    to: match e.to.split_first() {
                        None => String::new(),
                        Some((a, [])) => a.shown(),
                        Some((a, more)) => format!("{} +{}", a.shown(), more.len()),
                    },
                    count: r.get("cnt")?,
                    draft: r.get::<_, bool>("anydraft")?,
                    to_addr: e.to.first().map(|a| a.addr.clone()).unwrap_or_default(),
                    contact: None,
                    to_contact: None,
                })
            })
            .expect("rows")
            .filter_map(Result::ok)
            .collect();
        drop(st);
        // A page past the end carries no total.
        if rows.is_empty() && offset > 0 {
            p.truncate(p.len() - 2);
            total = self
                .db
                .query_row(
                    &format!("SELECT COUNT(*) FROM ({inner}) WHERE rn = 1"),
                    params_from_iter(p.iter()),
                    |r| r.get(0),
                )
                .unwrap_or(0);
        }
        (rows, total)
    }

    fn count_unread(&self, view: &View) -> u32 {
        let (w, p) = filter(view, &Query::default());
        self.db
            .query_row(
                &format!("SELECT COUNT(*) FROM messages m WHERE {w} AND m.seen = 0"),
                params_from_iter(p.iter()),
                |r| r.get(0),
            )
            .unwrap_or(0)
    }
}

impl MailStore for SqliteStore {
    fn mailboxes(&self, account: Option<&str>) -> Vec<Mailbox> {
        self.boxes(account)
    }
    fn put_mailboxes(&mut self, account: &str, boxes: &[Mailbox]) {
        self.put_boxes(account, boxes)
    }
    fn rename_mailbox(&mut self, account: &str, from: &str, to: &str, sep: char, name: &str) {
        self.rename_box(account, from, to, sep, name)
    }
    fn mailbox_infos(&self) -> Vec<MailboxInfo> {
        self.infos()
    }
    fn sync_state(&self, account: &str, mailbox: &str) -> Option<SyncState> {
        self.state(account, mailbox)
    }
    fn uids(&self, account: &str, mailbox: &str) -> Vec<u32> {
        let mut st = self
            .db
            .prepare_cached(
                "SELECT uid FROM messages WHERE account = ?1 AND mailbox = ?2 AND uid > 0",
            )
            .expect("uids");
        st.query_map([account, mailbox], |r| r.get(0))
            .expect("uids")
            .filter_map(Result::ok)
            .collect()
    }
    fn apply(&mut self, account: &str, mailbox: &str, changes: &Changes) -> Vec<i64> {
        self.apply_changes(account, mailbox, changes)
    }
    fn rows(&self, view: &View, query: &Query, offset: u32, limit: u32) -> (Vec<Row>, u32) {
        self.list(view, query, offset, limit)
    }
    fn thread(&self, account: &str, thread: &str) -> Vec<Stored> {
        self.thread_of(account, thread)
    }
    fn message(&self, id: i64) -> Option<Stored> {
        self.get(id)
    }
    fn raw(&self, id: i64) -> Option<Vec<u8>> {
        self.raw_of(id)
    }
    fn put_raw(&mut self, id: i64, raw: &[u8]) {
        self.store_raw(id, raw)
    }
    fn prune_bodies(&mut self, before: i64) -> usize {
        let tx = self.db.transaction().expect("tx");
        let n = tx
            .execute(
                "DELETE FROM bodies WHERE id IN (SELECT id FROM messages WHERE has_raw = 1 AND date < ?1)",
                [before],
            )
            .unwrap_or(0);
        tx.execute(
            "UPDATE messages SET has_raw = 0 WHERE has_raw = 1 AND date < ?1",
            [before],
        )
        .expect("prune");
        tx.commit().expect("commit");
        n
    }
    fn set_flags(&mut self, ids: &[i64], seen: Option<bool>, flagged: Option<bool>) {
        self.flags_local(ids, seen, flagged)
    }
    fn move_local(&mut self, ids: &[i64], to: &str) {
        self.move_to(ids, to)
    }
    fn labels_of(&self, account: &str, message_id: &str) -> Vec<String> {
        self.tags_of(account, message_id)
    }
    fn categories_of(&self, account: &str, message_id: &str) -> Vec<String> {
        SqliteStore::categories_of(self, account, message_id)
    }
    fn unread_tabs(&self, view: &View, tabs: &[(String, Tab)]) -> Vec<(String, u32)> {
        let (w, p) = filter(view, &Query::default());
        tabs.iter()
            .map(|(n, t)| (n.clone(), self.unread_in(&w, &p, t)))
            .collect()
    }
    fn label_local(&mut self, ids: &[i64], tag: &str, on: bool) {
        self.tag_local(ids, tag, on)
    }
    fn flags(&self, id: i64) -> Option<Flags> {
        self.get(id).map(|m| m.envelope.flags)
    }
    fn unread(&self, account: &str) -> u32 {
        let v = View::Unread;
        let q = Query {
            account: Some(account.to_lowercase()),
            ..Default::default()
        };
        let (w, p) = filter(&v, &q);
        self.db
            .query_row(
                &format!("SELECT COUNT(*) FROM messages m WHERE {w}"),
                params_from_iter(p.iter()),
                |r| r.get(0),
            )
            .unwrap_or(0)
    }
    fn view_unread(&self, view: &View) -> u32 {
        self.count_unread(view)
    }
    fn outbox_push(&mut self, account: &str, op: &Op) -> i64 {
        self.push_op(account, op, 0)
    }
    fn outbox_hold(&mut self, account: &str, op: &Op, due: i64) -> i64 {
        self.push_op(account, op, due)
    }
    fn outbox_cancel(&mut self, id: i64) -> bool {
        self.op_cancel(id)
    }
    fn restore(&mut self, ids: &[(i64, u32)], mailbox: &str) {
        self.put_back(ids, mailbox)
    }
    fn contacts(&self, prefix: &str, limit: u32) -> Vec<(String, String)> {
        self.contacts_like(prefix, limit)
    }
    fn draft_local(&mut self, e: &Envelope, raw: &[u8]) -> i64 {
        self.draft_insert(e, raw)
    }
    fn draft_gone(&mut self, account: &str, mailbox: &str, message_id: &str) {
        self.draft_delete(account, mailbox, message_id)
    }
    fn draft_ids(&self, account: &str) -> Vec<String> {
        self.drafts_of(account)
    }
    fn outbox(&self, account: &str) -> Vec<Pending> {
        self.pending(account)
    }
    fn outbox_done(&mut self, id: i64) {
        self.op_done(id)
    }
    fn outbox_retry(&mut self, id: i64) {
        self.op_retry(id)
    }
    fn remove_account(&mut self, account: &str) {
        for sql in [
            "DELETE FROM fts WHERE rowid IN (SELECT id FROM messages WHERE account = ?1)",
            "DELETE FROM messages WHERE account = ?1",
            "DELETE FROM mailboxes WHERE account = ?1",
            "DELETE FROM outbox WHERE account = ?1",
        ] {
            self.db.execute(sql, [account]).expect("remove account");
        }
    }
}

impl SearchIndex for SqliteStore {
    fn index(&mut self, id: i64, from: &str, to: &str, subject: &str, text: &str) {
        self.db
            .execute("DELETE FROM fts WHERE rowid = ?1", [id])
            .expect("fts");
        self.db
            .execute(
                "INSERT INTO fts(rowid, sender, rcpt, subject, body) VALUES (?1, ?2, ?3, ?4, ?5)",
                rusqlite::params![id, from, to, subject, text],
            )
            .expect("fts");
    }
    fn matching(&self, words: &[String]) -> Vec<i64> {
        let mut st = self
            .db
            .prepare_cached("SELECT rowid FROM fts WHERE fts MATCH ?1")
            .expect("fts");
        st.query_map([fts(words)], |r| r.get(0))
            .expect("fts")
            .filter_map(Result::ok)
            .collect()
    }
}
