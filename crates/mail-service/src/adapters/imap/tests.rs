use std::time::Duration;

use spectra_mail_core::config::{AccountConfig, Security, Server};
use spectra_mail_fake::{Fake, Security as FS, listen, seed};

use super::*;
use crate::ports::remote::RemoteMail;

pub(crate) struct Served {
    pub fake: Fake,
    pub account: AccountConfig,
    _tasks: Vec<spectra_rt::JoinHandle<()>>,
}

/// A fake server with `n` mails and an account pointed at it.
pub(crate) async fn served(sec: FS, n: usize) -> Served {
    let fake = Fake::new("me@fake.example", "secret", sec);
    seed::fill(
        &mut fake.store.lock().unwrap(),
        "me@fake.example",
        1_798_000_000,
        n,
        "t",
    );
    let (il, ip) = listen().await;
    let (sl, sp) = listen().await;
    let s = |port| match sec {
        FS::Tls => Server {
            host: "127.0.0.1".into(),
            port,
            security: Security::Tls,
        },
        FS::Starttls => Server {
            host: "127.0.0.1".into(),
            port,
            security: Security::Starttls,
        },
        FS::Plain => Server {
            host: "127.0.0.1".into(),
            port,
            security: Security::None,
        },
    };
    let account = AccountConfig {
        name: "work".into(),
        address: "me@fake.example".into(),
        imap: Some(s(ip)),
        smtp: Some(s(sp)),
        tls_cert: fake.cert.as_ref().map(|c| c.pem.clone()),
        ..Default::default()
    };
    let tasks = vec![fake.serve_imap(il), fake.serve_smtp(sl)];
    Served {
        fake,
        account,
        _tasks: tasks,
    }
}

#[spectra_rt::test]
async fn syncs_fully_then_only_what_changed() {
    let s = served(FS::Tls, 6).await;
    let mut r = ImapRemote::open(&s.account, "secret", folders, false)
        .await
        .unwrap();
    assert!(r.capabilities().condstore && r.capabilities().push);
    let boxes = r.mailboxes().await.unwrap();
    assert!(
        boxes
            .iter()
            .any(|b| b.role == Role::Inbox && b.name == "Inbox")
    );
    assert!(boxes.iter().any(|b| b.role == Role::Sent));
    let c = r.changes("INBOX", None, &[], 0).await.unwrap();
    assert_eq!(c.added.len(), 6, "five and a reply");
    assert!(
        c.added
            .iter()
            .all(|(e, raw)| raw.is_some() && !e.subject.is_empty())
    );
    let reply = c
        .added
        .iter()
        .find(|(e, _)| e.subject.starts_with("Re:"))
        .unwrap();
    assert_eq!(reply.0.references.len(), 1);
    // Bodies only of recent mail.
    let c0 = r.changes("INBOX", None, &[], i64::MAX).await.unwrap();
    assert!(c0.added.iter().all(|(_, raw)| raw.is_none()));
    // Nothing changed: nothing fetched.
    let again = r
        .changes("INBOX", Some(c.state), &[1, 2, 3, 4, 5, 6], 0)
        .await
        .unwrap();
    assert!(again.is_empty());
    // A new mail, a flag, a removal.
    s.fake.deliver(
        "INBOX",
        &seed::plain(
            ("A", "a@x.example"),
            "me@fake.example",
            "New",
            "hi",
            1_798_000_100,
            "n@x",
            &[],
        ),
        &[],
    );
    s.fake
        .store
        .lock()
        .unwrap()
        .store("INBOX", &[2], '+', &["\\Seen".into()]);
    s.fake
        .store
        .lock()
        .unwrap()
        .move_to("INBOX", &[3], "Trash", false);
    let c2 = r
        .changes("INBOX", Some(c.state), &[1, 2, 3, 4, 5, 6], 0)
        .await
        .unwrap();
    assert_eq!(c2.added.len(), 1);
    assert_eq!(c2.added[0].0.subject, "New");
    assert!(c2.flags.iter().any(|(u, f)| *u == 2 && f.seen));
    assert_eq!(c2.removed, [3]);
    // UIDVALIDITY changed: everything again.
    s.fake
        .store
        .lock()
        .unwrap()
        .boxes
        .get_mut("INBOX")
        .unwrap()
        .uidvalidity += 1;
    let c3 = r
        .changes("INBOX", Some(c2.state), &[1, 2], 0)
        .await
        .unwrap();
    assert!(c3.reset);
}

#[spectra_rt::test]
async fn changes_go_to_the_server() {
    let s = served(FS::Tls, 3).await;
    let mut r = ImapRemote::open(&s.account, "secret", folders, false)
        .await
        .unwrap();
    r.apply(&Op::Flags {
        mailbox: "INBOX".into(),
        uids: vec![1],
        seen: Some(true),
        flagged: Some(true),
    })
    .await
    .unwrap();
    {
        let st = s.fake.store.lock().unwrap();
        let f = &st.boxes["INBOX"].msgs[0].flags;
        assert!(f.contains(&"\\Seen".to_string()) && f.contains(&"\\Flagged".to_string()));
    }
    r.apply(&Op::Move {
        mailbox: "INBOX".into(),
        uids: vec![1],
        to: "Archive".into(),
    })
    .await
    .unwrap();
    assert_eq!(s.fake.store.lock().unwrap().boxes["Archive"].msgs.len(), 1);
    r.append("Sent", b"Subject: x\r\n\r\ny\r\n", true)
        .await
        .unwrap();
    assert_eq!(s.fake.store.lock().unwrap().boxes["Sent"].msgs.len(), 1);
    assert!(r.body("INBOX", 2).await.unwrap().is_some());
}

#[spectra_rt::test]
async fn refuses_wrong_passwords_and_certificates() {
    let s = served(FS::Tls, 1).await;
    let e = ImapRemote::open(&s.account, "wrong", folders, false)
        .await
        .err();
    assert_eq!(e, Some(RemoteError::Auth));
    let mut other = s.account.clone();
    other.tls_cert = Some(spectra_mail_fake::tls::Cert::self_signed().pem);
    assert!(matches!(
        ImapRemote::open(&other, "secret", folders, false)
            .await
            .err(),
        Some(RemoteError::Tls(_))
    ));
    other.tls_cert = None;
    assert!(
        matches!(
            ImapRemote::open(&other, "secret", folders, false)
                .await
                .err(),
            Some(RemoteError::Tls(_))
        ),
        "a self-signed server is not trusted by the system's roots"
    );
}

#[spectra_rt::test]
async fn starttls_idle_and_smtp() {
    let s = served(FS::Starttls, 2).await;
    let mut r = ImapRemote::open(&s.account, "secret", folders, false)
        .await
        .unwrap();
    assert_eq!(
        r.changes("INBOX", None, &[], 0).await.unwrap().added.len(),
        2
    );
    let mut idle = Idle::open(&s.account, "secret").await.unwrap().unwrap();
    assert!(
        !idle
            .wait("INBOX", Duration::from_millis(200))
            .await
            .unwrap(),
        "nothing came"
    );
    let f = s.fake.clone();
    let poke = spectra_rt::spawn(async move {
        spectra_rt::time::sleep(Duration::from_millis(300)).await;
        f.deliver("INBOX", b"Subject: pushed\r\n\r\nx\r\n", &[]);
    });
    assert!(
        idle.wait("INBOX", Duration::from_secs(5)).await.unwrap(),
        "IDLE saw it"
    );
    poke.await.unwrap();
    let smtp = crate::adapters::smtp::Smtp::new(&s.account, "secret");
    smtp.send(
        "me@fake.example",
        &["me@fake.example".into()],
        b"Subject: hi\r\n\r\n.dot\r\n",
    )
    .await
    .unwrap();
    let sent = s.fake.store.lock().unwrap().sent.clone();
    assert_eq!(sent.len(), 1);
    assert!(String::from_utf8_lossy(&sent[0].2).contains("\r\n.dot"));
    let bad = crate::adapters::smtp::Smtp::new(&s.account, "nope");
    assert_eq!(
        bad.send("me@fake.example", &["x@y".into()], b"x")
            .await
            .err(),
        Some(RemoteError::Auth)
    );
}
