use spectra_mail_core::Config;
use spectra_mail_core::config::AccountConfig;
use spectra_mail_fake::{Fake, Security, listen, seed};

use super::*;
use crate::domain::mailbox::{LabelKind, Role};

#[spectra_rt::test]
async fn a_fake_bridge_with_its_tree_and_its_certificate() {
    let mut fake = Fake::new("me@proton.example", "bridge-pass", Security::Starttls);
    fake.condstore = false;
    {
        let mut st = fake.store.lock().unwrap();
        seed::bridge_layout(&mut st);
        seed::fill(&mut st, "me@proton.example", 1_798_000_000, 3, "p");
    }
    let (il, ip) = listen().await;
    let (sl, sp) = listen().await;
    let _t = (fake.serve_imap(il), fake.serve_smtp(sl));
    let mut cfg = Config::default();
    cfg.proton.imap_port = ip;
    cfg.proton.smtp_port = sp;
    cfg.proton.cert = fake.cert.as_ref().unwrap().pem.clone();
    let a = ProtonProvider.settle(
        &AccountConfig {
            name: "proton".into(),
            kind: "proton".into(),
            address: "me@proton.example".into(),
            ..Default::default()
        },
        &cfg,
    );
    assert_eq!(a.imap.as_ref().unwrap().port, ip);
    ProtonProvider.ready(&a, &cfg).await.unwrap();
    let mut r = ProtonProvider.connect(&a, "bridge-pass").await.unwrap();
    assert!(!r.capabilities().condstore && r.capabilities().saves_sent);
    let boxes = r.mailboxes().await.unwrap();
    assert!(
        boxes
            .iter()
            .any(|b| b.name == "Trips" && b.kind == LabelKind::Folder)
    );
    assert!(
        boxes
            .iter()
            .any(|b| b.name == "Family" && b.kind == LabelKind::Tag)
    );
    assert!(
        !boxes
            .iter()
            .any(|b| b.path == "All Mail" || b.path == "Starred" || b.path == "Folders")
    );
    assert!(boxes.iter().any(|b| b.role == Role::Inbox));
    assert_eq!(
        ProtonProvider
            .connect(&a, "proton-pass")
            .await
            .err()
            .map(|e| explain(&e))
            .unwrap_or_default(),
        "Bridge refused the password: sign in to Proton again (Accounts)"
    );
}

#[spectra_rt::test]
async fn find_never_starts_bridge() {
    let (l, port) = listen().await;
    drop(l);
    let mut cfg = Config::default();
    cfg.proton.bridge = spectra_mail_core::config::Bridge::Find;
    cfg.proton.imap_port = port;
    let a = ProtonProvider.settle(
        &AccountConfig {
            kind: "proton".into(),
            ..Default::default()
        },
        &cfg,
    );
    assert_eq!(
        ProtonProvider.ready(&a, &cfg).await.err().as_deref(),
        Some(
            "Proton Mail Bridge isn't running: let Mail start it ([proton] bridge = \"run\", the default; Nix: programs.spectra.mail.proton.runBridge = true)"
        )
    );
}
