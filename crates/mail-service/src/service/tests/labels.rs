//! Labels and categories (M15) against the fake Bridge: a label on and off
//! at once here and on the server after, an inbox's category counts.

use std::sync::Arc;

use spectra_mail_core::model::Status;
use spectra_mail_core::protocol::{ClientMsg, Role, ServerMsg};
use spectra_secret::FakeStore;

use super::harness::*;

type Listed = (
    Vec<spectra_mail_core::model::Row>,
    Vec<spectra_mail_core::model::CategoryInfo>,
);

async fn list(l: &mut spectra_servicekit::link::Link, seq: u64, view: &str, query: &str) -> Listed {
    ask(
        l,
        ClientMsg::List {
            seq,
            view: view.into(),
            query: query.into(),
            offset: 0,
            limit: 0,
        },
        |m| match m {
            ServerMsg::List {
                seq: s,
                rows,
                categories,
                ..
            } if s == seq => Some((rows, categories)),
            _ => None,
        },
    )
    .await
}

const FAMILY: &str = "proton/Labels/Family";

#[spectra_rt::test]
async fn labels_on_and_off_reach_bridge() {
    let s = served(3).await;
    let dir = tempfile::tempdir().unwrap();
    let r = start(dir.path(), s.config.clone(), Arc::new(FakeStore::default())).await;
    let (mut app, _) = client(dir.path(), Role::App).await;
    state_where(&mut app, |st| {
        st.accounts.len() == 2 && st.accounts.iter().all(|a| a.status == Status::Online)
    })
    .await;
    let (rows, cats) = list(&mut app, 1, "proton/INBOX", "").await;
    // An inbox has its five categories; the seeded mail is from people.
    let ids: Vec<&str> = cats.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "primary",
            "social",
            "promotions",
            "newsletters",
            "transactions"
        ]
    );
    assert!(cats[0].total > 0 && cats[1..].iter().all(|c| c.total == 0));
    assert_eq!(
        list(&mut app, 2, "proton/INBOX", "category:social")
            .await
            .0
            .len(),
        0
    );
    assert!(list(&mut app, 3, "unified:sent", "").await.1.is_empty());
    let row = rows[0].clone();
    let label = |seq, on| ClientMsg::Label {
        seq,
        ids: vec![row.id.clone()],
        label: FAMILY.into(),
        on,
        whole: false,
    };
    // On: at once here, then on the server, once (the placeholder adopted).
    assert_eq!(done(&mut app, label(4, true), 4).await, "");
    let has = |rows: &[spectra_mail_core::model::Row]| {
        rows.iter()
            .find(|r| r.id == row.id)
            .is_some_and(|r| r.labels == [FAMILY])
    };
    assert!(has(&list(&mut app, 5, "proton/INBOX", "").await.0));
    until("Bridge's Labels/Family", || {
        s.proton.store.lock().unwrap().boxes["Labels/Family"]
            .msgs
            .len()
            == 1
    })
    .await;
    assert_eq!(
        done(
            &mut app,
            ClientMsg::Sync {
                seq: 6,
                account: "proton".into()
            },
            6
        )
        .await,
        ""
    );
    let (in_label, _) = list(&mut app, 7, FAMILY, "").await;
    assert_eq!(in_label.len(), 1);
    assert!(has(&list(&mut app, 8, "proton/INBOX", "").await.0));
    let msgs = ask(
        &mut app,
        ClientMsg::Thread {
            seq: 9,
            account: row.account.clone(),
            thread: row.thread.clone(),
        },
        |m| match m {
            ServerMsg::Thread {
                seq: 9, messages, ..
            } => Some(messages),
            _ => None,
        },
    )
    .await;
    assert!(msgs.iter().any(|m| m.labels == [FAMILY]));
    // Off: gone here at once, then from the server's label.
    assert_eq!(done(&mut app, label(10, false), 10).await, "");
    let (rows, _) = list(&mut app, 11, "proton/INBOX", "").await;
    assert!(
        rows.iter()
            .find(|r| r.id == row.id)
            .unwrap()
            .labels
            .is_empty()
    );
    until("Bridge's Labels/Family empty", || {
        s.proton.store.lock().unwrap().boxes["Labels/Family"]
            .msgs
            .is_empty()
    })
    .await;
    // The inbox copy stays; plain IMAP has no labels.
    assert!(
        !s.proton.store.lock().unwrap().boxes["INBOX"]
            .msgs
            .is_empty()
    );
    let (work, _) = list(&mut app, 12, "work/INBOX", "").await;
    let e = ClientMsg::Label {
        seq: 13,
        ids: vec![work[0].id.clone()],
        label: FAMILY.into(),
        on: true,
        whole: false,
    };
    assert!(done(&mut app, e, 13).await.contains("no label"));
    stop(app, r).await;
}
