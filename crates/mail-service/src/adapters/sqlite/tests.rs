use super::SqliteStore;
use crate::domain::draft::Op;
use crate::domain::mailbox::{LabelKind, Mailbox, Role};
use crate::domain::message::{Address, Envelope, Flags};
use crate::domain::search::Query;
use crate::domain::sync::{Changes, SyncState};
use crate::domain::view::View;
use crate::ports::index::SearchIndex;
use crate::ports::store::MailStore;

fn mb(account: &str, path: &str, role: Role, kind: LabelKind) -> Mailbox {
    Mailbox {
        account: account.into(),
        path: path.into(),
        name: path.into(),
        role,
        kind,
        selectable: true,
    }
}

fn env(uid: u32, id: &str, refs: &[&str], from: &str, subject: &str, date: i64) -> Envelope {
    Envelope {
        uid,
        message_id: id.into(),
        references: refs.iter().map(|s| s.to_string()).collect(),
        in_reply_to: refs.last().map(|s| s.to_string()),
        from: Address {
            name: from.into(),
            addr: format!("{}@example.org", from.to_lowercase()),
        },
        subject: subject.into(),
        date,
        ..Default::default()
    }
}

fn raw(text: &str) -> Option<Vec<u8>> {
    Some(format!("Subject: x\r\n\r\n{text}\r\n").into_bytes())
}

fn store() -> SqliteStore {
    let mut s = SqliteStore::memory();
    s.put_mailboxes(
        "work",
        &[
            mb("work", "INBOX", Role::Inbox, LabelKind::Folder),
            mb("work", "Sent", Role::Sent, LabelKind::Folder),
            mb("work", "Archive", Role::Archive, LabelKind::Folder),
        ],
    );
    s.put_mailboxes(
        "proton",
        &[
            mb("proton", "INBOX", Role::Inbox, LabelKind::Folder),
            mb("proton", "Labels/Trips", Role::Custom, LabelKind::Tag),
        ],
    );
    let state = SyncState {
        uidvalidity: 1,
        uidnext: 10,
        modseq: 0,
    };
    s.apply(
        "work",
        "INBOX",
        &Changes {
            state,
            added: vec![
                (
                    env(1, "a@x", &[], "Jonas", "Roadmap", 100),
                    raw("first draft of the roadmap"),
                ),
                (env(2, "b@x", &["a@x"], "Priya", "Re: Roadmap", 200), None),
            ],
            ..Default::default()
        },
    );
    let mut t = env(5, "t@x", &[], "Maya", "Train tickets", 300);
    t.flags.flagged = true;
    s.apply(
        "proton",
        "INBOX",
        &Changes {
            state,
            added: vec![(t.clone(), raw("seats 41 and 42"))],
            ..Default::default()
        },
    );
    // The same mail in its label: not twice in unified views.
    t.uid = 7;
    s.apply(
        "proton",
        "Labels/Trips",
        &Changes {
            state,
            added: vec![(t, None)],
            ..Default::default()
        },
    );
    s
}

#[test]
fn unified_inbox_has_one_row_per_conversation() {
    let s = store();
    let (rows, total) = s.rows(&View::Unified(Role::Inbox), &Query::default(), 0, 50);
    assert_eq!(total, 2);
    assert_eq!(rows[0].subject, "Train tickets");
    assert_eq!(rows[1].subject, "Re: Roadmap");
    assert_eq!(rows[1].count, 2);
    assert!(rows[1].unread);
    assert_eq!(
        s.rows(&View::Flagged, &Query::default(), 0, 50).1,
        1,
        "once, not again in its label"
    );
    assert_eq!(s.unread("work"), 2);
    assert_eq!(s.view_unread(&View::Unread), 3);
    let label = View::Mailbox {
        account: "proton".into(),
        path: "Labels/Trips".into(),
    };
    assert_eq!(s.rows(&label, &Query::default(), 0, 50).1, 1);
}

#[test]
fn search_finds_words_in_bodies_and_headers() {
    let mut s = store();
    let q = |t: &str| Query::parse(t);
    let all = View::Smart(Query::default());
    assert_eq!(
        s.rows(&all, &q("seats"), 0, 50).0[0].subject,
        "Train tickets"
    );
    assert_eq!(
        s.rows(&all, &q("roadm"), 0, 50).1,
        1,
        "prefix, one conversation"
    );
    assert_eq!(s.rows(&all, &q("from:priya"), 0, 50).1, 1);
    assert_eq!(
        s.rows(&all, &q("from:priya from:nobody@x"), 0, 50).1,
        1,
        "several from: are any of them"
    );
    assert_eq!(s.rows(&all, &q("account:proton is:flagged"), 0, 50).1, 1);
    assert_eq!(s.rows(&all, &q("nothing-like-this"), 0, 50).1, 0);
    // A body fetched later is searchable.
    let id = s
        .rows(&View::Unified(Role::Inbox), &q("from:priya"), 0, 1)
        .0[0]
        .id
        .split(':')
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    s.put_raw(id, b"Subject: x\r\n\r\nthe budget numbers\r\n");
    assert_eq!(s.rows(&all, &q("budget"), 0, 50).1, 1);
    assert_eq!(s.matching(&["budget".into()]), [id]);
}

#[test]
fn flags_moves_and_resync() {
    let mut s = store();
    let thread = s
        .rows(
            &View::Unified(Role::Inbox),
            &Query::parse("account:work"),
            0,
            1,
        )
        .0[0]
        .thread
        .clone();
    let msgs = s.thread("work", &thread);
    assert_eq!(msgs.len(), 2);
    let ids: Vec<i64> = msgs.iter().map(|m| m.id).collect();
    s.set_flags(&ids, Some(true), None);
    assert_eq!(s.unread("work"), 0);
    s.move_local(&ids[..1], "Archive");
    assert_eq!(s.uids("work", "INBOX"), [2]);
    // The server's copy in Archive takes the moved row's place.
    let state = SyncState {
        uidvalidity: 1,
        uidnext: 2,
        modseq: 0,
    };
    let new = s.apply(
        "work",
        "Archive",
        &Changes {
            state,
            added: vec![(env(1, "a@x", &[], "Jonas", "Roadmap", 100), None)],
            ..Default::default()
        },
    );
    assert!(new.is_empty());
    assert_eq!(s.uids("work", "Archive"), [1]);
    // Flags from the server, a removal, then a reset.
    s.apply(
        "work",
        "INBOX",
        &Changes {
            state,
            flags: vec![(
                2,
                Flags {
                    seen: false,
                    flagged: true,
                    ..Default::default()
                },
            )],
            ..Default::default()
        },
    );
    assert_eq!(s.unread("work"), 1);
    s.apply(
        "work",
        "INBOX",
        &Changes {
            state,
            removed: vec![2],
            ..Default::default()
        },
    );
    assert!(s.uids("work", "INBOX").is_empty());
    assert_eq!(s.sync_state("work", "INBOX"), Some(state));
}

#[test]
fn outbox_keeps_order_and_tries() {
    let mut s = store();
    let a = s.outbox_push(
        "work",
        &Op::Flags {
            mailbox: "INBOX".into(),
            uids: vec![1],
            seen: Some(true),
            flagged: None,
        },
    );
    let b = s.outbox_push(
        "work",
        &Op::Send {
            from: "me@x".into(),
            rcpt: vec!["y@x".into()],
            raw: b"x".to_vec(),
        },
    );
    s.outbox_retry(a);
    let p = s.outbox("work");
    assert_eq!((p[0].id, p[0].tries, p[1].id), (a, 1, b));
    s.outbox_done(a);
    assert_eq!(s.outbox("work").len(), 1);
    assert!(s.outbox("proton").is_empty());
}

#[test]
fn mailboxes_gone_take_their_mail() {
    let mut s = store();
    s.put_mailboxes(
        "proton",
        &[mb("proton", "INBOX", Role::Inbox, LabelKind::Folder)],
    );
    assert!(s.uids("proton", "Labels/Trips").is_empty());
    assert_eq!(
        s.mailbox_infos()
            .iter()
            .filter(|m| m.account == "proton")
            .count(),
        1
    );
    s.remove_account("work");
    assert!(s.mailboxes(Some("work")).is_empty());
}

// What the window did and the outbox hasn't sent yet wins over the
// server's older word: a sync in between must not flip it back.
#[test]
fn a_sync_keeps_pending_changes() {
    let mut s = store();
    let state = SyncState {
        uidvalidity: 1,
        uidnext: 10,
        modseq: 0,
    };
    let id = |s: &SqliteStore, uid: u32| {
        s.thread(
            "work",
            &s.rows(
                &View::Unified(Role::Inbox),
                &Query::parse("account:work"),
                0,
                1,
            )
            .0[0]
                .thread,
        )
        .into_iter()
        .find(|m| m.envelope.uid == uid)
        .unwrap()
        .id
    };
    let one = id(&s, 1);
    s.set_flags(&[one], Some(true), None);
    s.outbox_push(
        "work",
        &Op::Flags {
            mailbox: "INBOX".into(),
            uids: vec![1],
            seen: Some(true),
            flagged: None,
        },
    );
    s.apply(
        "work",
        "INBOX",
        &Changes {
            state,
            flags: vec![(1, Flags::default()), (2, Flags::default())],
            ..Default::default()
        },
    );
    assert_eq!(s.unread("work"), 1, "uid 1 stays read, uid 2 is unread");

    let two = id(&s, 2);
    s.move_local(&[two], "Archive");
    s.outbox_push(
        "work",
        &Op::Move {
            mailbox: "INBOX".into(),
            uids: vec![2],
            to: "Archive".into(),
        },
    );
    s.apply(
        "work",
        "INBOX",
        &Changes {
            state,
            added: vec![(env(2, "b@x", &["a@x"], "Priya", "Re: Roadmap", 200), None)],
            ..Default::default()
        },
    );
    assert_eq!(
        s.uids("work", "INBOX"),
        [1],
        "the moved one doesn't come back"
    );
}

// A held move (the undo window): the outbox keeps it with its due time;
// undo drops it and puts the message back as it was.
#[test]
fn a_held_move_undone() {
    let mut s = store();
    let one = s
        .thread(
            "work",
            &s.rows(
                &View::Unified(Role::Inbox),
                &Query::parse("account:work"),
                0,
                1,
            )
            .0[0]
                .thread,
        )
        .into_iter()
        .find(|m| m.envelope.uid == 1)
        .unwrap()
        .id;
    s.move_local(&[one], "Archive");
    let op = Op::Move {
        mailbox: "INBOX".into(),
        uids: vec![1],
        to: "Archive".into(),
    };
    let held = s.outbox_hold("work", &op, 5000);
    assert_eq!(s.outbox("work")[0].due, 5000);
    assert!(s.outbox_cancel(held));
    assert!(!s.outbox_cancel(held), "only once");
    s.restore(&[(one, 1)], "INBOX");
    assert_eq!(s.uids("work", "INBOX"), [1, 2]);
    assert!(s.outbox("work").is_empty());
}

#[test]
fn list_pages_carry_labels_and_the_total() {
    let s = store();
    let inbox = View::Unified(Role::Inbox);
    let (rows, total) = s.rows(&inbox, &Query::default(), 0, 1);
    assert_eq!((rows.len(), total), (1, 2));
    assert_eq!(rows[0].labels, ["proton/Labels/Trips"]);
    let (rows, total) = s.rows(&inbox, &Query::default(), 1, 1);
    assert_eq!((rows[0].subject.as_str(), total), ("Re: Roadmap", 2));
    assert!(rows[0].labels.is_empty());
    let (rows, total) = s.rows(&inbox, &Query::default(), 5, 1);
    assert_eq!((rows.len(), total), (0, 2), "past the end: still the total");
}

#[test]
fn row_labels_look_up_by_thread() {
    // Through the mailboxes SQLite walked every mail of the account for
    // each row: the list grew with the cache.
    let s = store();
    let plan: Vec<String> =
        s.db.prepare(&format!(
            "EXPLAIN QUERY PLAN SELECT t.account, {} FROM messages t",
            super::labels::ROW_LABELS
        ))
        .unwrap()
        .query_map([], |r| r.get::<_, String>(3))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert!(
        plan.iter()
            .any(|l| l.contains("SEARCH x USING INDEX messages_thread")),
        "{plan:?}"
    );
}

#[test]
fn bodies_live_apart_and_go_with_their_mail() {
    let mut s = store();
    let (rows, _) = s.rows(&View::Unified(Role::Inbox), &Query::default(), 0, 50);
    let id = |w: &str| w.rsplit(':').next().unwrap().parse::<i64>().unwrap();
    let train = id(&rows[0].id);
    assert!(s.message(train).unwrap().has_raw);
    assert!(s.raw(train).is_some());
    assert_eq!(s.prune_bodies(1000), 2, "the roadmap's and the tickets'");
    assert!(s.raw(train).is_none());
    assert!(!s.message(train).unwrap().has_raw);
    s.put_raw(train, b"Subject: x\r\n\r\nagain\r\n");
    assert!(s.message(train).unwrap().has_raw);
    s.remove_account("proton");
    let left: i64 =
        s.db.query_row("SELECT COUNT(*) FROM bodies", [], |r| r.get(0))
            .unwrap();
    assert_eq!(left, 0, "the tickets' body went with its account");
}

#[test]
fn a_version_4_cache_keeps_its_bodies() {
    let db = rusqlite::Connection::open_in_memory().unwrap();
    db.execute_batch(
        "CREATE TABLE messages(id INTEGER PRIMARY KEY, account TEXT NOT NULL, mailbox TEXT NOT NULL,
           uid INTEGER NOT NULL, thread TEXT NOT NULL, message_id TEXT NOT NULL,
           in_reply_to TEXT, refs TEXT NOT NULL, from_name TEXT NOT NULL,
           from_addr TEXT NOT NULL, to_json TEXT NOT NULL, cc_json TEXT NOT NULL,
           subject TEXT NOT NULL, date INTEGER NOT NULL, seen INTEGER NOT NULL,
           flagged INTEGER NOT NULL, answered INTEGER NOT NULL, draft INTEGER NOT NULL,
           size INTEGER NOT NULL, attachments INTEGER NOT NULL, snippet TEXT NOT NULL,
           raw BLOB, bulk INTEGER NOT NULL DEFAULT 0, UNIQUE(account, mailbox, uid));
         CREATE INDEX messages_thread ON messages(account, thread);
         INSERT INTO messages VALUES (1, 'work', 'INBOX', 1, 't', 'a@x', NULL, '[]', 'J', 'j@x',
           '[]', '[]', 'S', 100, 0, 0, 0, 0, 1, 0, '', X'6869', 1);
         INSERT INTO messages VALUES (2, 'work', 'INBOX', 2, 'u', 'b@x', NULL, '[]', 'J', 'j@x',
           '[]', '[]', 'S', 100, 0, 0, 0, 0, 1, 0, '', NULL, 0);
         PRAGMA user_version = 4;",
    )
    .unwrap();
    super::schema::init(&db).unwrap();
    let s = SqliteStore { db };
    assert_eq!(s.raw(1).as_deref(), Some(&b"hi"[..]));
    assert!(s.message(1).unwrap().has_raw);
    assert!(!s.message(2).unwrap().has_raw);
    assert!(s.message(1).unwrap().envelope.bulk);
}

const V4_MESSAGES: &str = r#"CREATE TABLE messages(id INTEGER PRIMARY KEY, account TEXT NOT NULL, mailbox TEXT NOT NULL,
  uid INTEGER NOT NULL, thread TEXT NOT NULL, message_id TEXT NOT NULL,
  in_reply_to TEXT, refs TEXT NOT NULL, from_name TEXT NOT NULL,
  from_addr TEXT NOT NULL, to_json TEXT NOT NULL, cc_json TEXT NOT NULL,
  subject TEXT NOT NULL, date INTEGER NOT NULL, seen INTEGER NOT NULL,
  flagged INTEGER NOT NULL, answered INTEGER NOT NULL, draft INTEGER NOT NULL,
  size INTEGER NOT NULL, attachments INTEGER NOT NULL, snippet TEXT NOT NULL,
  raw BLOB, bulk INTEGER NOT NULL DEFAULT 0, UNIQUE(account, mailbox, uid));
  INSERT INTO messages VALUES (1, 'work', 'INBOX', 1, 't', 'a@x', NULL, '[]', 'J', 'j@x',
    '[]', '[]', 'S', 100, 0, 0, 0, 0, 1, 0, '', X'6869', 0);
  INSERT INTO messages VALUES (-2, 'work', 'Drafts', -2, 'u', 'd@x', NULL, '[]', 'J', 'j@x',
    '[]', '[]', 'D', 100, 1, 0, 0, 1, 1, 0, '', X'6479', 0);
  CREATE TABLE outbox(id INTEGER PRIMARY KEY, account TEXT NOT NULL, op TEXT NOT NULL,
    tries INTEGER NOT NULL DEFAULT 0, due INTEGER NOT NULL DEFAULT 0);
  INSERT INTO outbox(account, op) VALUES ('work', '{"op":"flags","mailbox":"INBOX","uids":[1],"seen":true,"flagged":null}');
  PRAGMA user_version = 4;"#;

fn scratch(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("spectra-mail-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d.join("mail.db")
}

#[test]
fn a_half_migrated_version_4_file_finishes() {
    let path = scratch("half");
    let db = rusqlite::Connection::open(&path).unwrap();
    db.execute_batch(V4_MESSAGES).unwrap();
    // What the report found: bodies already there, messages unchanged.
    db.execute_batch("CREATE TABLE bodies(id INTEGER PRIMARY KEY, raw BLOB NOT NULL); INSERT INTO bodies VALUES (1, X'6869');")
        .unwrap();
    drop(db);
    let s = SqliteStore::open(&path).unwrap();
    assert_eq!(s.raw(1).as_deref(), Some(&b"hi"[..]));
    assert!(s.message(1).unwrap().has_raw);
    assert!(s.db.prepare("SELECT raw FROM messages").is_err());
    let v: i64 =
        s.db.pragma_query_value(None, "user_version", |r| r.get(0))
            .unwrap();
    assert_eq!(v, 6);
}

#[test]
fn two_openers_of_a_version_4_file_both_get_the_new_shape() {
    let path = scratch("race");
    let db = rusqlite::Connection::open(&path).unwrap();
    db.execute_batch(V4_MESSAGES).unwrap();
    drop(db);
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let p = path.clone();
            std::thread::spawn(move || SqliteStore::open(&p).map(|s| s.raw(1)))
        })
        .collect();
    for h in handles {
        assert_eq!(h.join().unwrap().unwrap().as_deref(), Some(&b"hi"[..]));
    }
}

#[test]
fn switching_to_wal_waits_for_a_busy_file() {
    let path = scratch("walbusy");
    let db = rusqlite::Connection::open(&path).unwrap();
    db.execute_batch("CREATE TABLE t(a); BEGIN IMMEDIATE;")
        .unwrap();
    let p = path.clone();
    let h = std::thread::spawn(move || SqliteStore::open(&p).map(|_| ()));
    std::thread::sleep(std::time::Duration::from_millis(300));
    db.execute_batch("COMMIT").unwrap();
    h.join().unwrap().unwrap();
}

#[test]
fn a_failing_migration_rebuilds_and_keeps_the_outbox_and_local_drafts() {
    let path = scratch("rebuild");
    let db = rusqlite::Connection::open(&path).unwrap();
    db.execute_batch(V4_MESSAGES).unwrap();
    // An index on raw makes DROP COLUMN fail: the migration cannot finish.
    db.execute_batch("CREATE INDEX messages_raw ON messages(raw);")
        .unwrap();
    drop(db);
    let s = SqliteStore::open(&path).unwrap();
    assert!(s.message(1).is_none(), "the cache was dropped");
    assert_eq!(s.pending("work").len(), 1, "the outbox stayed");
    assert_eq!(
        s.raw(-2).as_deref(),
        Some(&b"dy"[..]),
        "the local draft stayed"
    );
    assert!(s.message(-2).unwrap().has_raw);
    drop(s);
    SqliteStore::open(&path).unwrap();
}

#[test]
fn every_older_version_keeps_its_outbox() {
    for v in [1, 2, 3] {
        let path = scratch(&format!("old{v}"));
        let db = rusqlite::Connection::open(&path).unwrap();
        let due = if v == 1 {
            ""
        } else {
            ", due INTEGER NOT NULL DEFAULT 0"
        };
        db.execute_batch(&format!(
            r#"CREATE TABLE outbox(id INTEGER PRIMARY KEY, account TEXT NOT NULL, op TEXT NOT NULL,
               tries INTEGER NOT NULL DEFAULT 0{due});
             INSERT INTO outbox(account, op) VALUES ('work', '{{"op":"flags","mailbox":"INBOX","uids":[1],"seen":true,"flagged":null}}');
             PRAGMA user_version = {v};"#
        ))
        .unwrap();
        drop(db);
        let s = SqliteStore::open(&path).unwrap();
        assert_eq!(s.pending("work").len(), 1);
    }
}

#[test]
fn a_version_5_cache_keeps_its_mail_and_gains_the_message_id_index() {
    let db = rusqlite::Connection::open_in_memory().unwrap();
    super::schema::init(&db).unwrap();
    db.execute_batch(
        "INSERT INTO messages(account, mailbox, uid, thread, message_id, refs, from_name, from_addr,
           to_json, cc_json, subject, date, seen, flagged, answered, draft, size, attachments, snippet)
         VALUES ('work', 'INBOX', 1, 't', 'a@x', '[]', 'J', 'j@x', '[]', '[]', 'S', 100, 0, 0, 0, 0, 1, 0, '');
         DROP INDEX messages_msgid;
         PRAGMA user_version = 5;",
    )
    .unwrap();
    super::schema::init(&db).unwrap();
    let n: i64 = db
        .query_row("SELECT COUNT(*) FROM messages", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 1, "5 to 6 keeps the cache");
    let idx: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name = 'messages_msgid'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(idx, 1);
}
