//! Bridge refuses every login until it has loaded its users (a second or
//! so after its IMAP port opens): Mail tries again for a while before it
//! asks to sign in, and still asks when the password is really wrong.

use std::sync::Arc;
use std::sync::atomic::Ordering::SeqCst;

use spectra_mail_core::model::Status;
use spectra_mail_core::protocol::{Role, State};
use spectra_secret::FakeStore;

use super::harness::*;

fn proton(st: &State) -> Option<Status> {
    st.accounts
        .iter()
        .find(|a| a.name == "proton")
        .map(|a| a.status)
}

fn logins(s: &Servers) -> usize {
    s.proton
        .commands()
        .iter()
        .filter(|c| c.ends_with("LOGIN ***"))
        .count()
}

#[spectra_rt::test]
async fn a_bridge_still_starting_is_tried_again() {
    let s = served(1).await;
    s.proton.refuse_logins.store(2, SeqCst);
    let dir = tempfile::tempdir().unwrap();
    let r = start(dir.path(), s.config.clone(), Arc::new(FakeStore::default())).await;
    let (mut app, _) = client(dir.path(), Role::App).await;
    let mut seen = Vec::new();
    app.within(WAIT, |m| match m {
        spectra_mail_core::protocol::ServerMsg::State { state } => {
            let p = proton(&state);
            seen.extend(p);
            (p == Some(Status::Online)).then_some(())
        }
        _ => None,
    })
    .await
    .expect("online once Bridge has its users");
    assert!(!seen.contains(&Status::SignIn), "{seen:?}");
    assert!(logins(&s) >= 3, "{}", logins(&s));
    stop(app, r).await;
}

#[spectra_rt::test]
async fn a_refused_password_still_asks_to_sign_in() {
    let s = served(1).await;
    s.proton.refuse_logins.store(usize::MAX, SeqCst);
    let dir = tempfile::tempdir().unwrap();
    let r = start(dir.path(), s.config.clone(), Arc::new(FakeStore::default())).await;
    let (mut app, _) = client(dir.path(), Role::App).await;
    state_where(&mut app, |st| proton(st) == Some(Status::SignIn)).await;
    // Tried again within the grace (SETTLE), then given up.
    assert!(logins(&s) >= 2, "{}", logins(&s));
    stop(app, r).await;
}
