//! Folders and labels made, renamed and deleted (M24 LM1) against the fake
//! Bridge and a plain IMAP server: here at once, on the server after; a
//! delete waits its undo window.

use std::sync::Arc;

use spectra_mail_core::model::{MailboxInfo, Status};
use spectra_mail_core::protocol::{ClientMsg, Role, ServerMsg};
use spectra_secret::FakeStore;

use super::harness::*;

async fn tree(l: &mut spectra_servicekit::link::Link, seq: u64) -> Vec<MailboxInfo> {
    ask(l, ClientMsg::Tree { seq }, |m| match m {
        ServerMsg::Tree {
            seq: s, mailboxes, ..
        } if s == seq => Some(mailboxes),
        _ => None,
    })
    .await
}

fn has(boxes: &[MailboxInfo], id: &str) -> bool {
    boxes.iter().any(|b| b.id == id)
}

fn create(seq: u64, account: &str, kind: &str, parent: &str, name: &str) -> ClientMsg {
    ClientMsg::CreateBox {
        seq,
        account: account.into(),
        kind: kind.into(),
        parent: parent.into(),
        name: name.into(),
        label_ids: Vec::new(),
    }
}

fn on_server(s: &Servers, name: &str) -> bool {
    s.proton.store.lock().unwrap().boxes.contains_key(name)
}

#[spectra_rt::test]
async fn folders_and_labels_made_renamed_and_deleted() {
    let s = served(3).await;
    let dir = tempfile::tempdir().unwrap();
    let r = start(dir.path(), s.config.clone(), Arc::new(FakeStore::default())).await;
    let (mut app, st) = client(dir.path(), Role::App).await;
    let st = if st.accounts.iter().all(|a| a.status == Status::Online) {
        st
    } else {
        state_where(&mut app, |st| {
            st.accounts.len() == 2 && st.accounts.iter().all(|a| a.status == Status::Online)
        })
        .await
    };
    let caps = |n: &str| st.accounts.iter().find(|a| a.name == n).unwrap().manage;
    assert!(caps("proton").labels && caps("proton").nest);
    assert!(caps("work").folders && !caps("work").labels);

    // A folder inside Trips: here at once, on Bridge after.
    let m = create(1, "proton", "folder", "proton/Folders/Trips", "2026");
    assert_eq!(done(&mut app, m, 1).await, "");
    assert!(has(&tree(&mut app, 2).await, "proton/Folders/Trips/2026"));
    until("Bridge's Folders/Trips/2026", || {
        on_server(&s, "Folders/Trips/2026")
    })
    .await;

    // A new label put on a conversation as it is made.
    let row = s.proton.store.lock().unwrap().boxes["INBOX"].msgs.len();
    assert!(row > 0);
    let rows = ask(
        &mut app,
        ClientMsg::List {
            seq: 3,
            view: "proton/INBOX".into(),
            query: String::new(),
            offset: 0,
            limit: 0,
        },
        |m| match m {
            ServerMsg::List { seq: 3, rows, .. } => Some(rows),
            _ => None,
        },
    )
    .await;
    let m = ClientMsg::CreateBox {
        seq: 4,
        account: "proton".into(),
        kind: "tag".into(),
        parent: String::new(),
        name: "Receipts".into(),
        label_ids: vec![rows[0].id.clone()],
    };
    assert_eq!(done(&mut app, m, 4).await, "");
    until("Bridge's Labels/Receipts with the mail", || {
        s.proton
            .store
            .lock()
            .unwrap()
            .boxes
            .get("Labels/Receipts")
            .is_some_and(|b| !b.msgs.is_empty())
    })
    .await;

    // Refused before the server: a nested label, a name taken, a system box.
    assert!(
        !done(
            &mut app,
            create(5, "proton", "tag", "proton/Labels/Family", "x"),
            5
        )
        .await
        .is_empty()
    );
    assert!(
        done(&mut app, create(6, "proton", "folder", "", "Trips"), 6)
            .await
            .contains("exists")
    );
    let ren = |seq, id: &str, name: &str| ClientMsg::RenameBox {
        seq,
        id: id.into(),
        name: name.into(),
        parent: None,
    };
    assert!(
        !done(&mut app, ren(7, "proton/INBOX", "Post"), 7)
            .await
            .is_empty()
    );

    // Renamed with what is below it.
    assert_eq!(
        done(&mut app, ren(8, "proton/Folders/Trips", "Travel"), 8).await,
        ""
    );
    let t = tree(&mut app, 9).await;
    assert!(has(&t, "proton/Folders/Travel") && has(&t, "proton/Folders/Travel/2026"));
    assert!(!has(&t, "proton/Folders/Trips"));
    until("Bridge's Folders/Travel/2026", || {
        on_server(&s, "Folders/Travel/2026") && !on_server(&s, "Folders/Trips")
    })
    .await;

    // A delete undone never reaches the server; one left goes, its
    // subfolders too (Proton).
    let del = |seq| ClientMsg::DeleteBox {
        seq,
        id: "proton/Folders/Travel".into(),
    };
    assert_eq!(done(&mut app, del(10), 10).await, "");
    assert!(!has(
        &tree(&mut app, 11).await,
        "proton/Folders/Travel/2026"
    ));
    assert_eq!(done(&mut app, ClientMsg::Undo { seq: 12 }, 12).await, "");
    spectra_rt::time::sleep(HOLD * 2).await;
    assert!(on_server(&s, "Folders/Travel"));
    done(
        &mut app,
        ClientMsg::Sync {
            seq: 13,
            account: "proton".into(),
        },
        13,
    )
    .await;
    let t = tree(&mut app, 14).await;
    assert!(has(&t, "proton/Folders/Travel/2026"));
    assert_eq!(done(&mut app, del(15), 15).await, "");
    until("Bridge without Folders/Travel", || {
        !on_server(&s, "Folders/Travel") && !on_server(&s, "Folders/Travel/2026")
    })
    .await;

    // Plain IMAP: folders, no labels.
    assert_eq!(
        done(&mut app, create(16, "work", "folder", "", "Old"), 16).await,
        ""
    );
    until("the work server's Old", || {
        s.work.store.lock().unwrap().boxes.contains_key("Old")
    })
    .await;
    assert!(
        done(&mut app, create(17, "work", "tag", "", "x"), 17)
            .await
            .contains("no labels")
    );
    stop(app, r).await;
}
