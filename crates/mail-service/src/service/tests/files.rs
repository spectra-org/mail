//! Attachments: fetched on demand into the cache (a safe file name),
//! saved where the window's file dialog says, one or all.

use std::sync::Arc;

use spectra_mail_core::model::Status;
use spectra_mail_core::protocol::{ClientMsg, Role, ServerMsg};
use spectra_mail_fake::demo::mime::{Body, Mail};
use spectra_secret::FakeStore;

use super::harness::*;

#[spectra_rt::test]
async fn an_attachment_opened_and_saved() {
    let s = served(2).await;
    let file = Mail {
        id: "file@x".into(),
        from: ("Priya", "priya@example.org"),
        to: vec![("Me", "me@work.example")],
        cc: vec![],
        subject: "The plan".into(),
        date: now() - 60,
        refs: vec![],
        body: Body::File(
            "Attached.".into(),
            "../../plan v2.pdf",
            "application/pdf",
            b"%PDF-1.4 plan".to_vec(),
        ),
        bulk: false,
    };
    s.work.deliver("INBOX", &file.raw(), &[]);
    let dir = tempfile::tempdir().unwrap();
    let r = start(dir.path(), s.config.clone(), Arc::new(FakeStore::default())).await;
    let (mut app, _) = client(dir.path(), Role::App).await;
    state_where(&mut app, |st| {
        st.accounts.len() == 2 && st.accounts.iter().all(|a| a.status == Status::Online)
    })
    .await;
    let row = ask(
        &mut app,
        ClientMsg::List {
            seq: 1,
            view: "work/INBOX".into(),
            query: "has:file".into(),
            offset: 0,
            limit: 0,
        },
        |m| match m {
            ServerMsg::List { rows, .. } => rows.into_iter().next(),
            _ => None,
        },
    )
    .await;
    let get = |seq, save: Option<String>, index: Option<usize>| ClientMsg::Attachment {
        seq,
        id: row.id.clone(),
        index,
        save,
    };
    let path = |m| match m {
        ServerMsg::File { path, .. } => Some(std::path::PathBuf::from(path)),
        _ => None,
    };
    // Opened: in the cache, its name made safe, its bytes as sent.
    let opened = ask(&mut app, get(2, None, Some(0)), path).await;
    assert!(opened.starts_with(dir.path().join("cache")), "{opened:?}");
    assert_eq!(opened.file_name().unwrap(), "plan v2.pdf");
    assert_eq!(std::fs::read(&opened).unwrap(), b"%PDF-1.4 plan");
    // A file a failed or cut-short write left behind is made whole again, not
    // handed to the opener as it is.
    std::fs::write(&opened, b"%PD").unwrap();
    let again = ask(&mut app, get(6, None, Some(0)), path).await;
    assert_eq!(again, opened);
    assert_eq!(std::fs::read(&opened).unwrap(), b"%PDF-1.4 plan");
    // Saved to a file the dialog named, and all of them into a folder.
    let to = dir.path().join("saved.pdf");
    ask(
        &mut app,
        get(3, Some(to.display().to_string()), Some(0)),
        path,
    )
    .await;
    assert_eq!(std::fs::read(&to).unwrap(), b"%PDF-1.4 plan");
    let all = dir.path().join("all");
    std::fs::create_dir(&all).unwrap();
    ask(
        &mut app,
        get(4, Some(all.display().to_string()), None),
        path,
    )
    .await;
    assert_eq!(
        std::fs::read(all.join("plan v2.pdf")).unwrap(),
        b"%PDF-1.4 plan"
    );
    // No such part: an error, not a file.
    assert_ne!(done(&mut app, get(5, None, Some(7)), 5).await, "");
    stop(app, r).await;
}
