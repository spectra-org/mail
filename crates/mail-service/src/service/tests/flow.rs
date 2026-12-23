//! The service end to end against the fake servers: two accounts synced
//! into one inbox, a conversation read, a reply and a new mail sent, new
//! mail notified, a search, settings that outlive a restart, an account
//! added.

use std::sync::Arc;

use spectra_mail_core::model::{Draft, Row, Status};
use spectra_mail_core::protocol::{ClientMsg, Role, ServerMsg};
use spectra_mail_fake::seed;
use spectra_secret::{FakeStore, SecretStore};

use super::harness::*;

async fn rows(
    l: &mut spectra_servicekit::link::Link,
    seq: u64,
    view: &str,
    query: &str,
) -> Vec<Row> {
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
            ServerMsg::List { seq: s, rows, .. } if s == seq => Some(rows),
            _ => None,
        },
    )
    .await
}

#[spectra_rt::test]
async fn two_accounts_read_reply_send_and_notify() {
    let s = served(6).await;
    let dir = tempfile::tempdir().unwrap();
    let r = start(dir.path(), s.config.clone(), Arc::new(FakeStore::default())).await;
    let (mut app, _) = client(dir.path(), Role::App).await;
    let st = state_where(&mut app, |st| {
        st.accounts.len() == 2 && st.accounts.iter().all(|a| a.status == Status::Online)
    })
    .await;
    assert!(st.unread > 0);
    // The unified inbox: both accounts, a conversation collapsed to one row.
    let inbox = rows(&mut app, 1, "unified:inbox", "").await;
    assert!(
        inbox.iter().any(|r| r.account == "work") && inbox.iter().any(|r| r.account == "proton")
    );
    let conv = inbox
        .iter()
        .find(|r| r.account == "work" && r.count == 2)
        .expect("a conversation")
        .clone();
    // Proton's All Mail and Starred hold copies: not counted twice.
    let (_, boxes) = ask(&mut app, ClientMsg::Tree { seq: 2 }, |m| match m {
        ServerMsg::Tree {
            views, mailboxes, ..
        } => Some((views, mailboxes)),
        _ => None,
    })
    .await;
    assert!(boxes.iter().any(|b| b.id == "proton/Folders/Trips"));
    assert!(!boxes.iter().any(|b| b.path == "All Mail"));
    // Reading the conversation: both messages, the newest with its body.
    let msgs = ask(
        &mut app,
        ClientMsg::Thread {
            seq: 3,
            account: "work".into(),
            thread: conv.thread.clone(),
        },
        |m| match m {
            ServerMsg::Thread { messages, .. } => Some(messages),
            _ => None,
        },
    )
    .await;
    assert_eq!(msgs.len(), 2);
    let last = msgs.last().unwrap();
    assert!(
        last.body
            .as_ref()
            .is_some_and(|b| !b.text.is_empty() && !b.missing)
    );
    // Remote content this time only: nothing remembered for the sender.
    for (seq, remote, allowed) in [(40, Some(true), true), (41, None, false)] {
        let b = ask(
            &mut app,
            ClientMsg::Body {
                seq,
                id: last.id.clone(),
                original: None,
                remote,
            },
            |m| match m {
                ServerMsg::Body { seq: s, body, .. } if s == seq => Some(body),
                _ => None,
            },
        )
        .await;
        assert_eq!(b.allowed, allowed);
    }
    // Marked read here, then on the server.
    assert_eq!(
        done(
            &mut app,
            ClientMsg::Mark {
                seq: 4,
                ids: vec![last.id.clone()],
                read: Some(true),
                flagged: None
            },
            4
        )
        .await,
        ""
    );
    let work = s.work.clone();
    until("the server's \\Seen", || {
        let st = work.store.lock().unwrap();
        st.boxes["INBOX"].msgs.iter().any(|m| {
            m.raw
                .windows(last.message_id.len())
                .any(|w| w == last.message_id.as_bytes())
                && m.flags.iter().any(|f| f == "\\Seen")
        })
    })
    .await;
    // A reply from the alias it came to (none here: the address), and a new mail.
    let reply = Draft {
        account: "work".into(),
        to: vec![last.from_addr.clone()],
        subject: String::new(),
        text: "Thanks!".into(),
        reply_to: last.id.clone(),
        ..Default::default()
    };
    assert_eq!(
        done(
            &mut app,
            ClientMsg::Send {
                seq: 5,
                draft: reply
            },
            5
        )
        .await,
        ""
    );
    let new = Draft {
        account: "proton".into(),
        from: "me@proton.example".into(),
        to: vec!["friend@else.example".into()],
        subject: "Hello".into(),
        text: "From the other account.".into(),
        ..Default::default()
    };
    assert_eq!(
        done(&mut app, ClientMsg::Send { seq: 6, draft: new }, 6).await,
        ""
    );
    let bad = Draft {
        account: "work".into(),
        from: "ceo@else.example".into(),
        to: vec!["a@b.example".into()],
        ..Default::default()
    };
    assert_eq!(
        done(&mut app, ClientMsg::Send { seq: 7, draft: bad }, 7).await,
        "that from-address isn't one of this account's"
    );
    let (w, p) = (s.work.clone(), s.proton.clone());
    until("both sent", || {
        w.store.lock().unwrap().sent.len() == 1 && p.store.lock().unwrap().sent.len() == 1
    })
    .await;
    let sent = String::from_utf8_lossy(&w.store.lock().unwrap().sent[0].2).into_owned();
    assert!(
        sent.contains("In-Reply-To: <") && sent.contains("Subject: Re: "),
        "{sent}"
    );
    // Work keeps the copy in Sent itself; Bridge does it on its own.
    until("work's Sent copy", || {
        w.store.lock().unwrap().boxes["Sent"].msgs.len() == 1
    })
    .await;
    // New mail: pushed (IDLE), synced, notified; its click opens it.
    r.notes
        .click
        .store(true, std::sync::atomic::Ordering::Relaxed);
    s.work.deliver(
        "INBOX",
        &seed::plain(
            ("Nadia Brooks", "nadia@else.example"),
            "me@work.example",
            "Fresh news",
            "hi",
            now(),
            "fresh@x",
            &[],
        ),
        &[],
    );
    let shown = ask(&mut app, ClientMsg::Status { seq: 9 }, |m| match m {
        ServerMsg::Show { view, open, .. } => Some((view, open)),
        _ => None,
    })
    .await;
    let note = r.notes.all();
    assert_eq!(
        (note[0].from.as_str(), note[0].subject.as_str()),
        ("Nadia Brooks", "Fresh news")
    );
    let open = shown.1.expect("the notified conversation");
    assert_eq!(
        (shown.0.as_str(), open.account.as_str(), open.id.as_str()),
        ("unified:inbox", "work", note[0].id.as_str())
    );
    let thread = ask(
        &mut app,
        ClientMsg::Thread {
            seq: 10,
            account: open.account.clone(),
            thread: open.thread.clone(),
        },
        |m| match m {
            ServerMsg::Thread { messages, .. } => Some(messages),
            _ => None,
        },
    )
    .await;
    assert!(
        thread
            .iter()
            .any(|m| m.id == open.id && m.subject == "Fresh news")
    );
    assert_eq!(r.opened.load(std::sync::atomic::Ordering::Relaxed), 1);
    // Search over every account.
    let found = rows(&mut app, 8, "unified:inbox", "from:nadia").await;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].subject, "Fresh news");
    stop(app, r).await;
}

#[spectra_rt::test]
async fn settings_outlive_a_restart_and_accounts_are_added() {
    let s = served(2).await;
    let dir = tempfile::tempdir().unwrap();
    let secrets = Arc::new(FakeStore::default());
    let mut cfg = s.config.clone();
    // Only the Bridge account in the config; work comes through Add account.
    let work = cfg.accounts.remove(0);
    let r = start(dir.path(), cfg.clone(), secrets.clone()).await;
    let (mut app, _) = client(dir.path(), Role::App).await;
    let set = |seq, key: &str, value: serde_json::Value| ClientMsg::SetPref {
        seq,
        key: key.into(),
        value,
    };
    assert_eq!(
        done(&mut app, set(1, "sidebar", "rail".into()), 1).await,
        ""
    );
    assert_eq!(
        done(&mut app, set(2, "spellcheck:proton", "de_DE".into()), 2).await,
        ""
    );
    assert_ne!(done(&mut app, set(3, "../evil", 1.into()), 3).await, "");
    let found = ask(
        &mut app,
        ClientMsg::Discover {
            seq: 4,
            address: "me@proton.me".into(),
        },
        |m| match m {
            ServerMsg::Found { found, .. } => Some(found),
            _ => None,
        },
    )
    .await;
    assert_eq!(found.kind, "proton");
    let mut add = work.clone();
    add.name = String::new();
    let wrong = ClientMsg::AddAccount {
        seq: 5,
        account: add.clone(),
        password: "nope".into(),
    };
    let e = done(&mut app, wrong, 5).await;
    assert_eq!(e, "auth");
    let right = ClientMsg::AddAccount {
        seq: 6,
        account: add,
        password: "work-pass".into(),
    };
    assert_eq!(done(&mut app, right, 6).await, "");
    assert_eq!(
        secrets.get("mail/me").await.unwrap().as_deref(),
        Some("work-pass")
    );
    state_where(&mut app, |st| {
        st.accounts
            .iter()
            .any(|a| a.name == "me" && a.status == Status::Online)
    })
    .await;
    stop(app, r).await;
    // Again: the settings and the added account are still there.
    let r = start(dir.path(), cfg, secrets.clone()).await;
    let (mut app, st) = client(dir.path(), Role::App).await;
    assert_eq!(st.prefs["sidebar"], "rail");
    let st = state_where(&mut app, |st| st.accounts.len() == 2).await;
    let proton = st.accounts.iter().find(|a| a.name == "proton").unwrap();
    assert_eq!(proton.spellcheck, "de_DE");
    assert!(!st.accounts.iter().find(|a| a.name == "me").unwrap().managed);
    assert_eq!(
        done(
            &mut app,
            ClientMsg::RemoveAccount {
                seq: 1,
                name: "proton".into()
            },
            1
        )
        .await,
        "the config manages this account: remove it there"
    );
    assert_eq!(
        done(
            &mut app,
            ClientMsg::RemoveAccount {
                seq: 2,
                name: "me".into()
            },
            2
        )
        .await,
        ""
    );
    assert_eq!(secrets.get("mail/me").await.unwrap(), None);
    // A host sees counts, never an address.
    let (_host, hs) = client(dir.path(), Role::Host).await;
    assert!(!serde_json::to_string(&hs).unwrap().contains("@"));
    stop(app, r).await;
}
