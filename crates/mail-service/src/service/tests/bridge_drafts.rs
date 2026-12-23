//! Drafts against Bridge (M18): a half-typed recipient never reaches its
//! To header (Gluon refuses it and keeps a copy in "Recovered Messages"),
//! a refused save is not tried again, the recovery box never shows, and
//! copies of our own drafts there go; another client's stay.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use spectra_mail_core::model::{Draft, Status};
use spectra_mail_core::protocol::{ClientMsg, Role, ServerMsg};
use spectra_mail_fake::Fake;
use spectra_mail_fake::imap::gluon::RECOVERED;
use spectra_secret::FakeStore;
use spectra_servicekit::link::Link;

use super::harness::*;

fn raws(f: &Fake, b: &str) -> Vec<String> {
    f.store.lock().unwrap().boxes[b]
        .msgs
        .iter()
        .map(|m| String::from_utf8_lossy(&m.raw).into_owned())
        .collect()
}

fn appends(f: &Fake) -> Vec<String> {
    f.commands()
        .into_iter()
        .filter(|c| c.contains("APPEND \"Drafts\""))
        .collect()
}

async fn save(l: &mut Link, seq: u64, d: &Draft) -> (String, String) {
    ask(
        l,
        ClientMsg::SaveDraft {
            seq,
            draft: d.clone(),
        },
        |m| match m {
            ServerMsg::DraftSaved {
                seq: s,
                draft_id,
                id,
            } if s == seq => Some((draft_id, id)),
            ServerMsg::Done { seq: s, error } if s == seq => panic!("save: {error}"),
            _ => None,
        },
    )
    .await
}

/// Wakes the proton worker: a mark on one of its inbox mails.
async fn wake(l: &mut Link, seq: u64) {
    let rows = ask(
        l,
        ClientMsg::List {
            seq,
            view: "proton/INBOX".into(),
            query: String::new(),
            offset: 0,
            limit: 1,
        },
        |m| match m {
            ServerMsg::List { seq: s, rows, .. } if s == seq => Some(rows),
            _ => None,
        },
    )
    .await;
    let m = ClientMsg::Mark {
        seq: seq + 1,
        ids: vec![rows[0].id.clone()],
        read: Some(true),
        flagged: None,
    };
    assert_eq!(done(l, m, seq + 1).await, "");
}

#[spectra_rt::test]
async fn a_half_typed_recipient_stays_out_of_to() {
    let s = served(2).await;
    let dir = tempfile::tempdir().unwrap();
    let _r = start(dir.path(), s.config.clone(), Arc::new(FakeStore::default())).await;
    let (mut app, _) = client(dir.path(), Role::App).await;
    state_where(&mut app, |st| {
        st.accounts
            .iter()
            .any(|a| a.name == "proton" && a.status == Status::Online)
    })
    .await;
    let d = Draft {
        account: "proton".into(),
        to: vec!["Maya <maya@x.example>".into(), "mayab".into()],
        cc: vec!["ana li".into()],
        subject: "Tickets".into(),
        text: "Half".into(),
        ..Default::default()
    };
    let (_, id) = save(&mut app, 1, &d).await;
    until("the draft on Bridge", || {
        raws(&s.proton, "Drafts").len() == 1
    })
    .await;
    let raw = raws(&s.proton, "Drafts").remove(0);
    assert!(raw.contains("maya@x.example") && raw.contains("X-Spectra-Draft-To: mayab"));
    assert!(raws(&s.proton, RECOVERED).is_empty(), "Gluon took it");
    // The APPEND carries the draft's date, not none.
    let a = appends(&s.proton).remove(0);
    assert!(a.contains(" +0000\""), "{a}");
    // Reopened as typed.
    let back = ask(&mut app, ClientMsg::OpenDraft { seq: 2, id }, |m| match m {
        ServerMsg::DraftOf { seq: 2, draft } => Some(draft),
        _ => None,
    })
    .await;
    assert_eq!(back.to, ["Maya <maya@x.example>", "mayab"]);
    assert_eq!(back.cc, ["ana li"]);
}

#[spectra_rt::test]
async fn a_refused_draft_is_not_retried_and_its_recovered_copies_go() {
    let s = served(2).await;
    // Another client's mail in the recovery box: never ours to delete.
    s.proton.deliver(
        RECOVERED,
        b"Message-ID: <other@client>\r\nTo: x\r\n\r\nkeep",
        &[],
    );
    s.proton.refuse_appends.store(true, Ordering::Relaxed);
    let dir = tempfile::tempdir().unwrap();
    let _r = start(dir.path(), s.config.clone(), Arc::new(FakeStore::default())).await;
    let (mut app, _) = client(dir.path(), Role::App).await;
    state_where(&mut app, |st| {
        st.accounts
            .iter()
            .any(|a| a.name == "proton" && a.status == Status::Online)
    })
    .await;
    // Bridge's recovery box is never in the sidebar.
    let boxes = ask(&mut app, ClientMsg::Tree { seq: 1 }, |m| match m {
        ServerMsg::Tree { mailboxes, .. } => Some(mailboxes),
        _ => None,
    })
    .await;
    assert!(boxes.iter().any(|b| b.account == "proton"));
    assert!(!boxes.iter().any(|b| b.path == RECOVERED));

    let d = Draft {
        account: "proton".into(),
        to: vec!["maya@x.example".into()],
        text: "Refused".into(),
        ..Default::default()
    };
    let (key, _) = save(&mut app, 2, &d).await;
    until("one try", || appends(&s.proton).len() == 1).await;
    // The refusal left a copy in the recovery box; Mail drops it (a copy
    // of its own draft) and keeps the other client's.
    until("our recovered copy gone", || {
        let v = raws(&s.proton, RECOVERED);
        v.len() == 1 && v[0].contains("other@client")
    })
    .await;
    for seq in [10, 20, 30] {
        wake(&mut app, seq).await;
    }
    spectra_rt::time::sleep(std::time::Duration::from_millis(800)).await;
    assert_eq!(appends(&s.proton).len(), 1, "never tried again");
    // The draft is still here to edit.
    let drafts = ask(
        &mut app,
        ClientMsg::List {
            seq: 40,
            view: "proton/Drafts".into(),
            query: String::new(),
            offset: 0,
            limit: 0,
        },
        |m| match m {
            ServerMsg::List { seq: 40, rows, .. } => Some(rows),
            _ => None,
        },
    )
    .await;
    assert_eq!(drafts.len(), 1);
    let _ = key;
}
