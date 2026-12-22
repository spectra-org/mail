//! `pick`: the desktop's file chooser answers the window; without one the
//! window is told to show its own; a host may not ask.

use std::path::PathBuf;
use std::sync::Arc;

use spectra_mail_core::Config;
use spectra_mail_core::protocol::{ClientMsg, PickKind, Role, ServerMsg};
use spectra_secret::FakeStore;

use super::harness::*;
use crate::ports::chooser::Chosen;

fn pick(seq: u64, kind: PickKind, name: &str) -> ClientMsg {
    ClientMsg::Pick {
        seq,
        kind,
        title: "Save attachment".into(),
        name: name.into(),
        folder: "/dl".into(),
        parent: String::new(),
    }
}

async fn picked(l: &mut spectra_servicekit::link::Link, m: ClientMsg) -> ServerMsg {
    let seq = match &m {
        ClientMsg::Pick { seq, .. } => *seq,
        _ => 0,
    };
    ask(l, m, |r| match r {
        ServerMsg::Picked { seq: s, .. } | ServerMsg::Done { seq: s, .. } if s == seq => Some(r),
        _ => None,
    })
    .await
}

#[spectra_rt::test]
async fn the_chooser_picks_or_the_window_falls_back() {
    let dir = tempfile::tempdir().unwrap();
    let r = start(
        dir.path(),
        Config::default(),
        Arc::new(FakeStore::default()),
    )
    .await;
    let (mut app, _) = client(dir.path(), Role::App).await;
    let fallback = ServerMsg::Picked {
        seq: 1,
        paths: vec![],
        fallback: true,
    };
    assert_eq!(
        picked(&mut app, pick(1, PickKind::Open, "")).await,
        fallback
    );

    let two = vec![PathBuf::from("/a b.pdf"), PathBuf::from("/c")];
    *r.chooser.answer.lock().unwrap() = Ok(Chosen::Paths(two));
    let files = ServerMsg::Picked {
        seq: 2,
        paths: vec!["/a b.pdf".into(), "/c".into()],
        fallback: false,
    };
    assert_eq!(picked(&mut app, pick(2, PickKind::Open, "")).await, files);
    let one = ServerMsg::Picked {
        seq: 3,
        paths: vec!["/a b.pdf".into()],
        fallback: false,
    };
    assert_eq!(
        picked(&mut app, pick(3, PickKind::Save, "plan.pdf")).await,
        one,
        "a save takes one path"
    );
    let asked = r.chooser.asked.lock().unwrap().last().cloned().unwrap();
    assert_eq!(
        (asked.kind, asked.name.as_str()),
        (PickKind::Save, "plan.pdf")
    );
    assert_eq!(asked.folder, "/dl");

    *r.chooser.answer.lock().unwrap() = Ok(Chosen::Cancelled);
    let none = ServerMsg::Picked {
        seq: 4,
        paths: vec![],
        fallback: false,
    };
    assert_eq!(picked(&mut app, pick(4, PickKind::Folder, "")).await, none);
    *r.chooser.answer.lock().unwrap() = Err("the file chooser failed".into());
    let failed = ServerMsg::Done {
        seq: 5,
        error: "the file chooser failed".into(),
    };
    assert_eq!(picked(&mut app, pick(5, PickKind::Open, "")).await, failed);

    let (mut host, _) = client(dir.path(), Role::Host).await;
    let refused = picked(&mut host, pick(6, PickKind::Open, "")).await;
    assert!(matches!(refused, ServerMsg::Done { ref error, .. } if !error.is_empty()));
    assert_eq!(
        r.chooser.asked.lock().unwrap().len(),
        5,
        "no chooser for a host"
    );
    drop(host);
    stop(app, r).await;
}
