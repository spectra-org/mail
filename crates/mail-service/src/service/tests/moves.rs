//! Moving mail: held for the undo window, undone without the server ever
//! seeing it, or sent once the window has passed.

use std::sync::Arc;

use spectra_mail_core::model::{Row, Status};
use spectra_mail_core::protocol::{ClientMsg, Role, ServerMsg};
use spectra_secret::FakeStore;

use super::harness::*;

async fn inbox(l: &mut spectra_servicekit::link::Link, seq: u64) -> Vec<Row> {
    ask(
        l,
        ClientMsg::List {
            seq,
            view: "work/INBOX".into(),
            query: String::new(),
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

#[spectra_rt::test]
async fn a_move_undone_then_one_sent() {
    let s = served(4).await;
    let dir = tempfile::tempdir().unwrap();
    let r = start(dir.path(), s.config.clone(), Arc::new(FakeStore::default())).await;
    let (mut app, _) = client(dir.path(), Role::App).await;
    state_where(&mut app, |st| {
        st.accounts.len() == 2 && st.accounts.iter().all(|a| a.status == Status::Online)
    })
    .await;
    let before = inbox(&mut app, 1).await;
    let id = before[0].id.clone();
    let mv = |seq| ClientMsg::Move {
        seq,
        ids: vec![id.clone()],
        to: "work/Archive".into(),
        whole: false,
    };
    // Moved at once here; undone within the window: back, same id.
    assert_eq!(done(&mut app, mv(2), 2).await, "");
    assert!(!inbox(&mut app, 3).await.iter().any(|r| r.id == id));
    assert_eq!(done(&mut app, ClientMsg::Undo { seq: 4 }, 4).await, "");
    assert!(inbox(&mut app, 5).await.iter().any(|r| r.id == id));
    assert_eq!(done(&mut app, ClientMsg::Undo { seq: 6 }, 6).await, "gone");
    // The server never saw it.
    spectra_rt::time::sleep(HOLD * 2).await;
    assert!(
        s.work.store.lock().unwrap().boxes["Archive"]
            .msgs
            .is_empty()
    );
    // Not undone: it reaches the server after the window, and stays moved.
    assert_eq!(done(&mut app, mv(7), 7).await, "");
    until("the server's Archive", || {
        s.work.store.lock().unwrap().boxes["Archive"].msgs.len() == 1
    })
    .await;
    assert!(!inbox(&mut app, 8).await.iter().any(|r| r.id == id));
    // A row with its whole conversation: every message of it goes.
    let conv = inbox(&mut app, 9)
        .await
        .into_iter()
        .find(|r| r.count == 2)
        .expect("a conversation");
    let whole = ClientMsg::Move {
        seq: 10,
        ids: vec![conv.id.clone()],
        to: "work/Archive".into(),
        whole: true,
    };
    assert_eq!(done(&mut app, whole, 10).await, "");
    assert!(
        !inbox(&mut app, 11)
            .await
            .iter()
            .any(|r| r.thread == conv.thread)
    );
    stop(app, r).await;
}
