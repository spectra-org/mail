//! Signing accounts in for the accounts page (the kit's add form and
//! detail): Test connection, Sign in again, Sign out. Errors are the kit's
//! kinds (`auth`, `tls`, `connection`, `timeout`, `server`, `no_bridge`,
//! `no_password`), which the window puts in words.

use std::sync::Arc;
use std::time::Instant;

use spectra_mail_core::config::AccountConfig;
use spectra_mail_core::model::Check;

use super::Hub;
use super::accounts::{self, APP};
use crate::adapters;
use crate::ports::RemoteError;

/// A provider error as a kit kind.
pub fn kind(e: &RemoteError) -> &'static str {
    match e {
        RemoteError::Auth => "auth",
        RemoteError::Tls(_) => "tls",
        RemoteError::Network(w) if w.contains("timed out") => "timeout",
        RemoteError::Network(_) => "connection",
        RemoteError::Protocol(_) => "server",
    }
}

/// Signs in once and out: the time it took, or the kind of failure.
pub async fn try_sign_in(hub: &Hub, c: &AccountConfig, secret: &str) -> Result<u64, String> {
    let p = adapters::provider(&c.kind).ok_or("bad_kind")?;
    let cfg = hub.config();
    let settled = p.settle(c, &cfg);
    p.ready(&settled, &cfg).await.map_err(|why| {
        eprintln!("mail: not ready: {why}");
        match c.kind.as_str() {
            "proton" if why.contains("certificate") => "bridge_cert",
            "proton" => "no_bridge",
            _ => "server",
        }
    })?;
    if secret.is_empty() {
        return Err("no_password".into());
    }
    let t = Instant::now();
    let remote = p.connect(&settled, secret).await.map_err(|e| kind(&e))?;
    let ms = t.elapsed().as_millis() as u64;
    remote.logout().await;
    Ok(ms)
}

fn server_name(kind: &str) -> String {
    if kind == "proton" {
        "Proton Mail Bridge"
    } else {
        "IMAP"
    }
    .into()
}

/// Test connection: a form (`password` with it), else the kept `name`.
pub async fn test(
    hub: &Arc<Hub>,
    form: Option<AccountConfig>,
    name: &str,
    password: String,
) -> Check {
    let (c, secret) = match form {
        Some(mut c) => {
            if c.kind.is_empty() {
                c.kind = "imap".into();
            }
            let secret = if password.is_empty() {
                external(hub, &c).await
            } else {
                password
            };
            (c, secret)
        }
        None => match hub.live(name) {
            Some(l) => {
                let secret = l.secret.resolve(&hub.secrets).await.unwrap_or_default();
                (l.account.config.clone(), secret)
            }
            None => {
                return Check {
                    account: name.into(),
                    problem: "not_found".into(),
                    ..Default::default()
                };
            }
        },
    };
    let account = if name.is_empty() {
        c.name.clone()
    } else {
        name.into()
    };
    match try_sign_in(hub, &c, &secret).await {
        Ok(ms) => Check {
            account,
            ok: true,
            server: server_name(&c.kind),
            latency_ms: Some(ms),
            ..Default::default()
        },
        Err(problem) => Check {
            account,
            problem,
            server: server_name(&c.kind),
            ..Default::default()
        },
    }
}

/// The password of a form with a password file or command ("" without).
pub async fn external(hub: &Hub, c: &AccountConfig) -> String {
    if c.password_file.is_none() && c.password_command.is_none() {
        return String::new();
    }
    let kit = spectra_accounts::Account {
        name: c.name.clone(),
        kind: c.kind.clone(),
        fields: accounts::fields(c),
        source: spectra_accounts::Source::App,
        locked: Vec::new(),
        adopted: false,
        prefs: Default::default(),
    };
    spectra_accounts::secret::SecretRef::of(APP, &kit, "password", None)
        .resolve(&hub.secrets)
        .await
        .unwrap_or_default()
}

/// Sign in again: checks the password, keeps it, restarts the worker.
pub async fn login(hub: &Arc<Hub>, name: &str, password: String) -> Result<(), String> {
    let live = hub.live(name).ok_or("not_found")?;
    if live.secret.external() {
        return Err("not_keyring".into());
    }
    try_sign_in(hub, &live.account.config, &password).await?;
    spectra_secret::store_new(hub.secrets.as_ref(), &live.secret.key, &password)
        .await
        .map_err(|_| "keyring")?;
    eprintln!("mail: signed in again");
    accounts::restart(hub, name);
    Ok(())
}

/// Sign out: the keyring forgets the password; the account stays and
/// waits for a sign-in.
pub async fn logout(hub: &Arc<Hub>, name: &str) -> Result<(), String> {
    let live = hub.live(name).ok_or("not_found")?;
    if live.secret.external() {
        return Err("not_keyring".into());
    }
    hub.secrets
        .delete(&live.secret.key)
        .await
        .map_err(|_| "keyring")?;
    eprintln!("mail: signed out");
    accounts::restart(hub, name);
    Ok(())
}
