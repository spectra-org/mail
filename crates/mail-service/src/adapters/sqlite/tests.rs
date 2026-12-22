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
