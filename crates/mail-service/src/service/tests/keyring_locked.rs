//! A keyring still locked at login (the lock screen unlocks it later):
//! nothing logs in, Bridge is not started, nothing asks to unlock; the
//! accounts go online by themselves once it unlocks.

use std::sync::Arc;

use spectra_mail_core::config::Bridge;
use spectra_mail_core::model::Status;
use spectra_mail_core::protocol::{Role, State};
use spectra_secret::FakeStore;

use super::harness::*;

fn all(st: &State, s: Status, error: &str) -> bool {
    st.accounts.len() == 2
        && st
            .accounts
            .iter()
            .all(|a| a.status == s && a.error == error)
}

fn logins(s: &Servers) -> usize {
    [&s.work, &s.proton]
        .iter()
        .flat_map(|f| f.commands())
        .filter(|c| c.contains("LOGIN"))
        .count()
}

#[spectra_rt::test]
async fn a_locked_keyring_waits_for_its_unlock() {
    let mut s = served(1).await;
    s.config.proton.bridge = Bridge::Run;
    let dir = tempfile::tempdir().unwrap();
    let secrets = Arc::new(FakeStore::locked());
    let r = start(dir.path(), s.config.clone(), secrets.clone()).await;
    let (mut app, first) = client(dir.path(), Role::App).await;
    if !all(&first, Status::Offline, "keyring_locked") {
        state_where(&mut app, |st| all(st, Status::Offline, "keyring_locked")).await;
    }
    spectra_rt::time::sleep(std::time::Duration::from_millis(300)).await;
    assert_eq!(logins(&s), 0, "no login while locked");
    assert_eq!(secrets.prompts(), 0);
    secrets.unlock_now();
    state_where(&mut app, |st| all(st, Status::Online, "")).await;
    assert_eq!(secrets.prompts(), 0);
    stop(app, r).await;
}
