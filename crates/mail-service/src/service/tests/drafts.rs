//! Drafts end to end: saved here at once and to the server's Drafts once
//! (never two copies), reopened as they were, shown in their
//! conversation, discarded with an undo, dropped when sent; another
//! client's draft opens too. Address completion from mail seen.

use std::sync::Arc;

use spectra_mail_core::model::{Draft, Message, Row, Status};
use spectra_mail_core::protocol::{ClientMsg, Role, ServerMsg};
use spectra_secret::FakeStore;
use spectra_servicekit::link::Link;

use super::harness::*;

async fn rows(l: &mut Link, seq: u64, view: &str) -> Vec<Row> {
    ask(
        l,
        ClientMsg::List {
            seq,
            view: view.into(),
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

async fn open(l: &mut Link, seq: u64, id: &str) -> Draft {
    ask(
        l,
        ClientMsg::OpenDraft { seq, id: id.into() },
        |m| match m {
            ServerMsg::DraftOf { seq: s, draft } if s == seq => Some(draft),
            ServerMsg::Done { seq: s, error } if s == seq => panic!("open: {error}"),
            _ => None,
        },
    )
    .await
}

async fn thread(l: &mut Link, seq: u64, account: &str, thread: &str) -> Vec<Message> {
    ask(
        l,
        ClientMsg::Thread {
            seq,
            account: account.into(),
            thread: thread.into(),
        },
        |m| match m {
            ServerMsg::Thread {
                seq: s, messages, ..
            } if s == seq => Some(messages),
            _ => None,
        },
    )
    .await
}

/// The server's drafts: (Message-ID line present, raw text).
fn server_drafts(s: &Servers) -> Vec<String> {
    s.work.store.lock().unwrap().boxes["Drafts"]
        .msgs
        .iter()
        .map(|m| String::from_utf8_lossy(&m.raw).into_owned())
        .collect()
}

#[spectra_rt::test]
async fn a_draft_saved_reopened_sent_and_discarded() {
    let s = served(4).await;
    let dir = tempfile::tempdir().unwrap();
    let r = start(dir.path(), s.config.clone(), Arc::new(FakeStore::default())).await;
    let (mut app, _) = client(dir.path(), Role::App).await;
    state_where(&mut app, |st| {
        st.accounts.len() == 2 && st.accounts.iter().all(|a| a.status == Status::Online)
    })
    .await;
    let file = dir.path().join("plan.pdf");
    std::fs::write(&file, b"%PDF plan").unwrap();

    // A new mail, saved three times while typing: one copy on the server,
    // the newest, and one row in Drafts here.
    let mut d = Draft {
        account: "work".into(),
        to: vec!["Ana Lima <ana@example.org>".into()],
        bcc: vec!["boss@example.org".into()],
        subject: "Plan".into(),
        text: "First".into(),
        attachments: vec![file.display().to_string()],
        ..Default::default()
    };
    let (key, id) = save(&mut app, 1, &d).await;
    assert!(!key.is_empty());
    d.draft_id = key.clone();
    d.text = "Second".into();
    save(&mut app, 2, &d).await;
    d.text = "Third, the last".into();
    let (key2, id) = {
        let _ = id;
        save(&mut app, 3, &d).await
    };
    assert_eq!(key2, key, "the same draft");
    assert_eq!(rows(&mut app, 4, "work/Drafts").await.len(), 1);
    until("one draft on the server, the newest", || {
        let v = server_drafts(&s);
        v.len() == 1 && v[0].contains("Third, the last")
    })
    .await;
    spectra_rt::time::sleep(std::time::Duration::from_millis(600)).await;
    assert_eq!(server_drafts(&s).len(), 1, "never two copies");
    // Reopened as it was: addresses, Bcc, subject, text, its file.
    let back = open(&mut app, 5, &id).await;
    assert_eq!(back.to, ["Ana Lima <ana@example.org>"]);
    assert_eq!(back.bcc, ["boss@example.org"]);
    assert_eq!(back.subject, "Plan");
    assert_eq!(back.text, "Third, the last");
    assert_eq!(back.draft_id, key);
    assert_eq!(back.attachments.len(), 1);
    assert_eq!(std::fs::read(&back.attachments[0]).unwrap(), b"%PDF plan");

    // Sent: it reaches SMTP (with its file, without a Bcc header), and
    // every copy of the draft goes.
    let mut out = back.clone();
    out.account = "work".into();
    assert_eq!(
        done(&mut app, ClientMsg::Send { seq: 6, draft: out }, 6).await,
        ""
    );
    until("sent through SMTP", || {
        s.work
            .store
            .lock()
            .unwrap()
            .sent
            .iter()
            .any(|(_, rcpt, raw)| {
                let t = String::from_utf8_lossy(raw);
                rcpt.contains(&"boss@example.org".to_string())
                    && t.contains("plan.pdf")
                    && !t.contains("boss@example.org")
            })
    })
    .await;
    until("the draft gone on the server", || {
        server_drafts(&s).is_empty()
    })
    .await;
    assert!(rows(&mut app, 7, "work/Drafts").await.is_empty());
    // Sent lists show whom it went to.
    let mut to = Vec::new();
    for seq in 70..110 {
        let sent = rows(&mut app, seq, "work/Sent").await;
        to = sent
            .iter()
            .filter(|r| r.subject == "Plan")
            .map(|r| r.to.clone())
            .collect();
        if !to.is_empty() {
            break;
        }
        spectra_rt::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert_eq!(to, ["Ana Lima"]);

    // A reply draft shows in its conversation and reopens as a reply.
    let conv = rows(&mut app, 8, "work/INBOX").await.remove(0);
    let read = ClientMsg::Mark {
        seq: 80,
        ids: vec![conv.id.clone()],
        read: Some(true),
        flagged: None,
    };
    assert_eq!(done(&mut app, read, 80).await, "");
    let reply = Draft {
        account: "work".into(),
        to: vec![conv.from_addr.clone()],
        text: "Half a reply".into(),
        reply_to: conv.id.clone(),
        ..Default::default()
    };
    let (rkey, rid) = save(&mut app, 9, &reply).await;
    let msgs = thread(&mut app, 10, "work", &conv.thread).await;
    assert!(
        msgs.iter().any(|m| m.draft && m.id == rid),
        "in its conversation"
    );
    // The newest mail that is not a draft still comes with its body.
    let real = msgs.iter().rev().find(|m| !m.draft).unwrap();
    assert!(real.body.is_some(), "the answered mail has its body");
    // Addresses come whole ("Name <addr>"): Reply all needs them.
    assert!(real.to.iter().all(|a| a.contains('@')), "{:?}", real.to);
    let rb = open(&mut app, 11, &rid).await;
    assert_eq!(rb.reply_to, conv.id);
    assert!(rb.subject.starts_with("Re: "));

    // Discarded, then taken back (saved again) within the hold: it stays.
    let discard = |seq| ClientMsg::DiscardDraft {
        seq,
        account: "work".into(),
        draft_id: rkey.clone(),
    };
    assert_eq!(done(&mut app, discard(12), 12).await, "");
    assert!(rows(&mut app, 13, "work/Drafts").await.is_empty());
    save(&mut app, 14, &rb).await;
    spectra_rt::time::sleep(HOLD * 2).await;
    until("the reply draft on the server", || {
        server_drafts(&s).len() == 1
    })
    .await;
    // Discarded for good: gone on the server after the hold.
    assert_eq!(done(&mut app, discard(15), 15).await, "");
    until("the discarded draft gone", || server_drafts(&s).is_empty()).await;

    // Another client's draft: synced, opened.
    s.work.deliver(
        "Drafts",
        b"From: me@work.example\r\nTo: lena@example.org\r\nSubject: Elsewhere\r\nMessage-ID: <other@x>\r\n\r\nWritten on the phone\r\n",
        &["\\Draft"],
    );
    assert_eq!(
        done(
            &mut app,
            ClientMsg::Sync {
                seq: 16,
                account: "work".into()
            },
            16
        )
        .await,
        ""
    );
    let mut other = Vec::new();
    for seq in 17..60 {
        other = rows(&mut app, seq, "work/Drafts").await;
        if !other.is_empty() {
            break;
        }
        spectra_rt::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    let o = open(&mut app, 61, &other[0].id).await;
    assert_eq!(o.to, ["lena@example.org"]);
    assert_eq!(o.text, "Written on the phone");
    assert_eq!(o.draft_id, "other@x");

    // Completion: addresses seen in mail.
    let c = ask(
        &mut app,
        ClientMsg::Contacts {
            seq: 62,
            prefix: "ana".into(),
        },
        |m| match m {
            ServerMsg::Contacts { seq: 62, contacts } => Some(contacts),
            _ => None,
        },
    )
    .await;
    assert!(c.iter().any(|x| x.contains("ana@example.org")), "{c:?}");
    stop(app, r).await;
}
