//! The accounts page's calls: Test connection on a form and on a kept
//! account, the add form's field errors, Sign out and Sign in again.

use std::sync::Arc;

use spectra_mail_core::model::{Check, Status};
use spectra_mail_core::protocol::{ClientMsg, Role, ServerMsg};
use spectra_secret::{FakeStore, SecretStore};

use super::harness::*;

fn checked(m: ServerMsg) -> Option<Check> {
    match m {
        ServerMsg::Checked { check, .. } => Some(check),
        _ => None,
    }
}

#[spectra_rt::test]
async fn test_add_sign_out_and_in_again() {
    let s = served(2).await;
    let dir = tempfile::tempdir().unwrap();
    let secrets = Arc::new(FakeStore::default());
    let mut cfg = s.config.clone();
    let mut form = cfg.accounts.remove(0);
    let r = start(dir.path(), cfg, secrets.clone()).await;
    let (mut app, st) = client(dir.path(), Role::App).await;
    let proton = &st.accounts[0];
    assert_eq!(proton.auth, "password");
    assert_eq!(proton.host, "127.0.0.1");

    form.name = "me".into();
    let test = |seq, password: &str| ClientMsg::TestAccount {
        seq,
        account: Some(form.clone()),
        name: String::new(),
        password: password.into(),
    };
    let bad = ask(&mut app, test(1, "nope"), checked).await;
    assert_eq!(
        (bad.ok, bad.problem.as_str(), bad.account.as_str()),
        (false, "auth", "me")
    );
    let good = ask(&mut app, test(2, "work-pass"), checked).await;
    assert!(good.ok && good.latency_ms.is_some(), "{good:?}");
    assert_eq!(good.server, "IMAP");

    let add = |seq, name: &str| ClientMsg::AddAccount {
        seq,
        account: {
            let mut f = form.clone();
            f.name = name.into();
            f
        },
        password: "work-pass".into(),
    };
    assert_eq!(done(&mut app, add(3, "proton"), 3).await, "taken");
    assert_eq!(done(&mut app, add(4, "my work"), 4).await, "bad_name");
    assert_eq!(done(&mut app, add(5, "me"), 5).await, "");
    state_where(&mut app, |st| {
        st.accounts
            .iter()
            .any(|a| a.name == "me" && a.status == Status::Online)
    })
    .await;
    let kept = ClientMsg::TestAccount {
        seq: 6,
        account: None,
        name: "me".into(),
        password: String::new(),
    };
    assert!(ask(&mut app, kept, checked).await.ok);

    let out = ClientMsg::LogoutAccount {
        seq: 7,
        name: "me".into(),
    };
    let needed = |st: &spectra_mail_core::protocol::State| {
        st.accounts
            .iter()
            .any(|a| a.name == "me" && a.login == "needed")
    };
    assert_eq!(done_and(&mut app, out, 7, needed).await, "");
    assert_eq!(secrets.get("mail/me").await.unwrap(), None);
    let login = |seq, password: &str| ClientMsg::LoginAccount {
        seq,
        name: "me".into(),
        password: password.into(),
    };
    assert_eq!(done(&mut app, login(8, "nope"), 8).await, "auth");
    assert_eq!(done(&mut app, login(9, "work-pass"), 9).await, "");
    state_where(&mut app, |st| {
        st.accounts
            .iter()
            .any(|a| a.name == "me" && a.status == Status::Online && a.login.is_empty())
    })
    .await;
    stop(app, r).await;
}
