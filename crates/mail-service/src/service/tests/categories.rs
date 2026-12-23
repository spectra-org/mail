//! Proton's categories (M24 CT2a) against the fake Bridge with Mail's
//! patch: the inbox's tabs, a conversation moved to another category (held
//! with Undo, then Proton's label call), and what a tab counts.

use std::sync::Arc;

use spectra_mail_core::model::{Row, Status};
use spectra_mail_core::protocol::{ClientMsg, Role, ServerMsg};
use spectra_secret::FakeStore;

use super::harness::*;

async fn tab(
    l: &mut spectra_servicekit::link::Link,
    seq: u64,
    view: &str,
    category: &str,
) -> Vec<Row> {
    ask(
        l,
        ClientMsg::List {
            seq,
            view: view.into(),
            query: format!("category:{category}"),
            offset: 0,
            limit: 0,
        },
        |m| match m {
            ServerMsg::List { seq: s, rows, .. } if s == seq => Some(rows),
            _ => None,
        },
    )
    .await
}

fn in_box(s: &Servers, name: &str) -> usize {
    s.proton.store.lock().unwrap().boxes[name].msgs.len()
}

#[spectra_rt::test]
async fn tabs_and_a_conversation_moved_to_another_category() {
    // Proton: mail 0 (Primary), mail 1 with its reply and mail 3 (read)
    // in Promotions; work: three conversations.
    let s = served(4).await;
    spectra_mail_fake::seed::bridge_categories(&mut s.proton.store.lock().unwrap());
    let dir = tempfile::tempdir().unwrap();
    let r = start(dir.path(), s.config.clone(), Arc::new(FakeStore::default())).await;
    let (mut app, _) = client(dir.path(), Role::App).await;
    state_where(&mut app, |st| {
        st.accounts.len() == 2 && st.accounts.iter().all(|a| a.status == Status::Online)
    })
    .await;
    // The sync fills the category boxes after the inbox.
    let mut promo = Vec::new();
    for i in 0..50 {
        promo = tab(&mut app, 100 + i, "proton/INBOX", "promotions").await;
        if promo.len() == 2 {
            break;
        }
        spectra_rt::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert_eq!(promo.len(), 2);
    assert!(promo.iter().all(|r| r.category == "promotions"));
    let primary = tab(&mut app, 1, "proton/INBOX", "primary").await;
    assert_eq!(primary.len(), 1);
    assert_eq!(primary[0].category, "primary");
    // The unified inbox: the plain account's mail has no category, so Primary.
    let all = tab(&mut app, 2, "unified:inbox", "primary").await;
    assert_eq!(all.len(), 1 + 3);
    assert!(tab(&mut app, 3, "proton/INBOX", "social").await.is_empty());

    // Unread per tab (the shown ones).
    let unread = ask(
        &mut app,
        ClientMsg::Tabs {
            seq: 4,
            view: "proton/INBOX".into(),
        },
        |m| match m {
            ServerMsg::Tabs { seq: 4, unread, .. } => Some(unread),
            _ => None,
        },
    )
    .await;
    assert_eq!(unread.get("promotions"), Some(&1));
    assert_eq!(unread.get("primary"), Some(&1));
    assert_eq!(unread.get("social"), Some(&0));
    assert!(!unread.contains_key("updates"));

    // To Social, the whole conversation (two mails): here at once, undone without Bridge seeing it.
    let id = promo[0].id.clone();
    let go = |seq| ClientMsg::Categorize {
        seq,
        ids: vec![id.clone()],
        category: "social".into(),
    };
    assert_eq!(done(&mut app, go(5), 5).await, "");
    assert_eq!(tab(&mut app, 6, "proton/INBOX", "social").await.len(), 1);
    assert_eq!(
        tab(&mut app, 7, "proton/INBOX", "promotions").await.len(),
        1
    );
    assert_eq!(done(&mut app, ClientMsg::Undo { seq: 8 }, 8).await, "");
    assert_eq!(
        tab(&mut app, 9, "proton/INBOX", "promotions").await.len(),
        2
    );
    assert!(tab(&mut app, 10, "proton/INBOX", "social").await.is_empty());
    spectra_rt::time::sleep(HOLD * 2).await;
    assert_eq!(in_box(&s, "Categories/Social"), 0);

    // Again, past the window: Proton's label call; the mail stays in Inbox.
    assert_eq!(done(&mut app, go(11), 11).await, "");
    until("Bridge's Categories/Social", || {
        in_box(&s, "Categories/Social") == 2
    })
    .await;
    assert_eq!(in_box(&s, "Categories/Promotions"), 1);
    assert_eq!(in_box(&s, "INBOX"), 4);
    // After the next sync it is still where it went.
    spectra_rt::time::sleep(HOLD).await;
    assert_eq!(tab(&mut app, 12, "proton/INBOX", "social").await.len(), 1);
    assert_eq!(
        tab(&mut app, 13, "proton/INBOX", "promotions").await.len(),
        1
    );

    // Plain IMAP has none; an unknown category is refused.
    let work = tab(&mut app, 14, "work/INBOX", "primary").await;
    let no = ClientMsg::Categorize {
        seq: 15,
        ids: vec![work[0].id.clone()],
        category: "social".into(),
    };
    assert_ne!(done(&mut app, no, 15).await, "");
    let bad = ClientMsg::Categorize {
        seq: 16,
        ids: vec![id.clone()],
        category: "cats".into(),
    };
    assert_ne!(done(&mut app, bad, 16).await, "");

    // New mail notifies from Primary only (`[notifications] categories`).
    let mail = |subject: &str, id: &str| {
        spectra_mail_fake::seed::plain(
            ("Nadia Brooks", "nadia@else.example"),
            "me@proton.example",
            subject,
            "hi",
            now(),
            id,
            &[],
        )
    };
    for (subject, id, to) in [
        ("Sale today", "promo@x", "Promotions"),
        ("Lunch?", "lunch@x", "Primary"),
    ] {
        // At once, as Gluon adds a mail to all its mailboxes.
        let raw = mail(subject, id);
        let mut st = s.proton.store.lock().unwrap();
        st.append(&format!("Categories/{to}"), &raw, &[]);
        st.append("INBOX", &raw, &[]);
    }
    // (The fake wakes only an IDLE that waits right then.)
    until("a notification", || {
        s.proton.changed.notify_waiters();
        !r.notes.all().is_empty()
    })
    .await;
    let notes = r.notes.all();
    assert_eq!(notes.len(), 1);
    assert_eq!((notes[0].subject.as_str(), notes[0].more), ("Lunch?", 0));
    stop(app, r).await;
}
