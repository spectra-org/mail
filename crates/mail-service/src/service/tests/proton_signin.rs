//! Proton's sign-in in Mail (M12) against a fake Bridge control: a wrong
//! password, a wrong code, the code, the mailbox password, then the
//! account kept with the Bridge password; the Proton password is never
//! kept anywhere.

use std::sync::Arc;

use spectra_mail_core::model::Status;
use spectra_mail_core::protocol::{ClientMsg, Role, ServerMsg};
use spectra_mail_fake::control::{Control, ProtonUser};
use spectra_secret::FakeStore;
use spectra_servicekit::link::Link;

use super::harness::*;

/// The answer: the step asked, or "done:<error>".
async fn step(l: &mut Link, m: ClientMsg, seq: u64) -> String {
    ask(l, m, |r| match r {
        ServerMsg::SignInStep { seq: s, step, .. } if s == seq => Some(step),
        ServerMsg::Done { seq: s, error } if s == seq => Some(format!("done:{error}")),
        _ => None,
    })
    .await
}

#[spectra_rt::test]
async fn proton_signs_in_with_code_and_mailbox_password() {
    let s = served(2).await;
    let bridge = tempfile::tempdir().unwrap();
    let control = Control::new(vec![ProtonUser {
        address: "me@proton.example".into(),
        password: "proton-pass".into(),
        code: Some("123456".into()),
        mailbox_password: Some("mailbox-pass".into()),
        bridge_password: s.proton.password.clone(),
        addresses: vec!["me@proton.example".into(), "alias@proton.example".into()],
    }]);
    let log = control.log.clone();
    let task = control.serve(bridge.path()).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let secrets = Arc::new(FakeStore::default());
    let mut cfg = s.config.clone();
    let mut form = cfg.accounts.remove(1);
    cfg.accounts.clear();
    cfg.proton.settings = bridge.path().to_string_lossy().into_owned();
    cfg.proton.bridge = spectra_mail_core::config::Bridge::Find;
    let r = start(dir.path(), cfg, secrets.clone()).await;
    let (mut app, _) = client(dir.path(), Role::App).await;
    form.name = "pm".into();
    let sign_in = |seq, password: &str| ClientMsg::SignIn {
        seq,
        account: Some(form.clone()),
        name: String::new(),
        password: password.into(),
    };
    let answer = |seq, code: &str, second: &str| ClientMsg::SignInAnswer {
        seq,
        name: "pm".into(),
        code: code.into(),
        second_password: second.into(),
    };

    assert_eq!(step(&mut app, sign_in(1, "wrong"), 1).await, "done:auth");
    assert_eq!(step(&mut app, sign_in(2, "proton-pass"), 2).await, "code");
    assert_eq!(
        step(&mut app, answer(3, "000000", ""), 3).await,
        "done:code"
    );
    // A wrong code keeps the sign-in: the right one goes on.
    assert_eq!(
        step(&mut app, answer(4, "123 456", ""), 4).await,
        "second_password"
    );
    assert_eq!(
        step(&mut app, answer(5, "", "nope"), 5).await,
        "done:second_password"
    );
    assert_eq!(
        step(&mut app, answer(6, "", "mailbox-pass"), 6).await,
        "done:"
    );
    let st = state_where(&mut app, |st| {
        st.accounts
            .iter()
            .any(|a| a.name == "pm" && a.status == Status::Online)
    })
    .await;
    let pm = st.accounts.iter().find(|a| a.name == "pm").unwrap();
    assert!(
        pm.identities.contains(&"alias@proton.example".to_string()),
        "{:?}",
        pm.identities
    );
    // The keyring has the Bridge password, nothing has the Proton one.
    let items = secrets.items.lock().unwrap().clone();
    assert_eq!(
        items.get("mail/pm").map(String::as_str),
        Some("bridge-pass")
    );
    assert!(
        !items
            .values()
            .any(|v| v.contains("proton-pass") || v.contains("mailbox-pass"))
    );
    for f in walk(dir.path()) {
        let t = std::fs::read(&f).unwrap_or_default();
        let t = String::from_utf8_lossy(&t);
        assert!(
            !t.contains("proton-pass") && !t.contains("mailbox-pass"),
            "{}",
            f.display()
        );
    }
    // An answer without a sign-in running.
    assert_eq!(
        step(&mut app, answer(7, "1", ""), 7).await,
        "done:not_started"
    );
    assert!(log.lock().unwrap().iter().any(|m| m == "Login2Passwords"));
    task.abort();
    stop(app, r).await;
}

#[spectra_rt::test]
async fn no_bridge_control_says_so() {
    let s = served(1).await;
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = s.config.clone();
    let mut form = cfg.accounts.remove(1);
    cfg.accounts.clear();
    cfg.proton.settings = dir.path().join("none").to_string_lossy().into_owned();
    cfg.proton.bridge = spectra_mail_core::config::Bridge::Find;
    let r = start(dir.path(), cfg, Arc::new(FakeStore::default())).await;
    let (mut app, _) = client(dir.path(), Role::App).await;
    form.name = "pm".into();
    let m = ClientMsg::SignIn {
        seq: 1,
        account: Some(form),
        name: String::new(),
        password: "x".into(),
    };
    assert_eq!(step(&mut app, m, 1).await, "done:no_bridge");
    stop(app, r).await;
}

fn walk(d: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(walk(&p));
        } else {
            out.push(p);
        }
    }
    out
}
