//! `spectra-mail wait-keyring`: returns once the keyring is unlocked, so the
//! units started at login (Mail, Contacts, Bridge; nix/home/mail.nix) touch it
//! only then. It only reads the default collection's `Locked` and listens for
//! its signals (the kit's `wait_unlocked`): never `Unlock`, never a prompt.
//! A collection that stays locked waits for good: the lock screen's PAM run,
//! or the user, unlocks it. Nothing to wait for (no session bus, no Secret
//! Service on it nor one to start after `GRACE`, no default collection):
//! returns at once, the services then use password files or show the error.

use std::num::NonZeroUsize;
use std::time::Duration;

use spectra_rt::stream::StreamExt;
use spectra_secret::{Keyring, SecretStore};
use zbus::{MatchRule, MessageStream};

const DEST: &str = "org.freedesktop.secrets";
/// A Secret Service that is neither running nor activatable may still come
/// (KWallet's starts with the desktop): how long to wait for its name.
pub const GRACE: Duration = Duration::from_secs(30);

#[derive(Debug, PartialEq, Eq)]
pub enum Waited {
    Unlocked,
    NoService,
}

pub async fn run() -> anyhow::Result<()> {
    let Ok(c) = zbus::Connection::session().await else {
        eprintln!("spectra-mail: no session bus: not waiting for a keyring");
        return Ok(());
    };
    match wait_on(&c, GRACE).await {
        Waited::Unlocked => eprintln!("spectra-mail: the keyring is unlocked"),
        Waited::NoService => eprintln!("spectra-mail: no Secret Service: not waiting"),
    }
    Ok(())
}

pub async fn wait_on(c: &zbus::Connection, grace: Duration) -> Waited {
    if !present(c, grace).await {
        return Waited::NoService;
    }
    Keyring::with_connection(c.clone(), "Spectra Mail")
        .wait_unlocked()
        .await;
    Waited::Unlocked
}

/// Its name has an owner, the bus can start it, or it gets one within `grace`.
async fn present(c: &zbus::Connection, grace: Duration) -> bool {
    // Subscribed first, then asked: no new owner slips through.
    let owners = MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender("org.freedesktop.DBus")
        .interface("org.freedesktop.DBus")
        .member("NameOwnerChanged")
        .arg(0, DEST)
        .build();
    let mut owners = match owners {
        Ok(rule) => MessageStream::for_match_rule(rule, c, NonZeroUsize::new(4))
            .await
            .ok(),
        Err(_) => None,
    };
    let Ok(bus) = zbus::fdo::DBusProxy::new(c).await else {
        return false;
    };
    let Ok(name) = zbus::names::BusName::try_from(DEST) else {
        return false;
    };
    if bus.name_has_owner(name).await.unwrap_or(false) {
        return true;
    }
    let startable = bus
        .list_activatable_names()
        .await
        .is_ok_and(|names| names.iter().any(|n| n.as_str() == DEST));
    if startable {
        return true;
    }
    match owners.as_mut() {
        Some(o) => matches!(
            spectra_rt::time::timeout(grace, o.next()).await,
            Ok(Some(_))
        ),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use spectra_portal::fake::private_bus;

    use super::*;

    async fn connect(address: &str) -> zbus::Connection {
        zbus::connection::Builder::address(address)
            .build()
            .await
            .unwrap()
    }

    #[spectra_rt::test]
    async fn no_secret_service_waits_only_the_grace() {
        let Some(bus) = private_bus() else {
            return eprintln!("no dbus-daemon on PATH: skipped");
        };
        let c = connect(&bus.address).await;
        let t = std::time::Instant::now();
        assert_eq!(
            wait_on(&c, Duration::from_millis(300)).await,
            Waited::NoService
        );
        assert!(t.elapsed() < Duration::from_secs(3), "{:?}", t.elapsed());
    }

    #[spectra_rt::test]
    async fn a_secret_service_that_comes_late_is_waited_for() {
        let Some(bus) = private_bus() else {
            return eprintln!("no dbus-daemon on PATH: skipped");
        };
        let c = connect(&bus.address).await;
        let late = connect(&bus.address).await;
        drop(spectra_rt::spawn(async move {
            spectra_rt::time::sleep(Duration::from_millis(200)).await;
            late.request_name(DEST).await.unwrap();
            std::future::pending::<()>().await;
        }));
        assert!(present(&c, Duration::from_secs(5)).await);
    }
}
