//! The accounts: the config's (locked) merged with the ones added in the
//! window (`accounts.json`), each with a running worker. Passwords: the
//! account's `password_file`/`password_command`, else the keyring
//! (`mail/<name>`).

use std::sync::{Arc, Mutex};

use spectra_accounts::secret::SecretRef;
use spectra_accounts::{Declared, Stored, merge, store};
use spectra_mail_core::config::AccountConfig;
use spectra_mail_core::model::Status;
use spectra_rt::sync::{Notify, mpsc, oneshot};

use super::Hub;
use crate::adapters;
use crate::domain::account::Account;
use crate::ports::store::MailStore;

pub const APP: &str = "mail";

/// A question for the account's worker, which holds the session.
pub enum Ask {
    Body {
        mailbox: String,
        uid: u32,
        reply: oneshot::Sender<Option<Vec<u8>>>,
    },
}

pub struct Live {
    pub name: String,
    pub account: Account,
    pub secret: SecretRef,
    status: Mutex<(Status, String)>,
    /// Sync now (a `sync`, an outbox entry).
    pub wake: Notify,
    pub asks: mpsc::UnboundedSender<Ask>,
    task: Mutex<Option<spectra_rt::JoinHandle<()>>>,
}

impl Live {
    pub fn status(&self) -> (Status, String) {
        self.status.lock().unwrap().clone()
    }

    pub fn set_status(&self, s: Status, why: &str) -> bool {
        let mut cur = self.status.lock().unwrap();
        let changed = cur.0 != s || cur.1 != why;
        *cur = (s, why.to_string());
        changed
    }

    pub fn stop(&self) {
        if let Some(t) = self.task.lock().unwrap().take() {
            t.abort();
        }
    }
}

/// The merged list: (the kit's account, ours).
pub fn merged(hub: &Hub) -> Vec<(spectra_accounts::Account, AccountConfig)> {
    let cfg = hub.config();
    let declared: Vec<Declared> = cfg
        .accounts
        .iter()
        .filter_map(|a| Declared::from_entry(a, "imap"))
        .collect();
    let stored = hub
        .accounts_file
        .as_deref()
        .map(|p| store::load(p, APP))
        .unwrap_or_default();
    merge(&declared, &stored)
        .into_iter()
        .filter_map(|a| match a.to::<AccountConfig>() {
            Ok(c) if c.validate().is_ok() => Some((a, c)),
            Ok(c) => {
                eprintln!(
                    "mail: account {}: {}",
                    a.name,
                    c.validate()
                        .err()
                        .map(|e| e.to_string())
                        .unwrap_or_default()
                );
                None
            }
            Err(e) => {
                eprintln!("mail: account {}: {e}", a.name);
                None
            }
        })
        .collect()
}

/// Starts a worker per new or changed account, stops the gone ones.
pub fn reload(hub: &Arc<Hub>) {
    let want = merged(hub);
    let mut lives = hub.accounts.lock().unwrap();
    let mut next = Vec::new();
    for (i, (kit, c)) in want.iter().enumerate() {
        let account = Account::from_config(c, i, kit.managed());
        if let Some(pos) = lives
            .iter()
            .position(|l| l.name == c.name && l.account == account)
        {
            next.push(lives.remove(pos));
            continue;
        }
        let (tx, rx) = mpsc::unbounded_channel();
        let live = Arc::new(Live {
            name: c.name.clone(),
            account,
            secret: SecretRef::of(APP, kit, "password", None),
            status: Mutex::new((Status::Connecting, String::new())),
            wake: Notify::new(),
            asks: tx,
            task: Mutex::new(None),
        });
        let task = spectra_rt::spawn(super::worker::run(hub.clone(), live.clone(), rx));
        *live.task.lock().unwrap() = Some(task);
        next.push(live);
    }
    for gone in lives.drain(..) {
        gone.stop();
    }
    *lives = next;
    drop(lives);
    hub.recount();
}

/// Add account's last step: signs in once to check, then keeps it.
pub async fn add(hub: &Arc<Hub>, mut c: AccountConfig, password: String) -> Result<(), String> {
    c.name = c.name.trim().to_string();
    if c.name.is_empty() {
        c.name = c.address.split('@').next().unwrap_or_default().to_string();
    }
    if c.kind.is_empty() {
        c.kind = "imap".into();
    }
    c.validate().map_err(|e| e.to_string())?;
    if merged(hub).iter().any(|(a, _)| a.name == c.name) {
        return Err(format!("there is an account {:?} already", c.name));
    }
    let Some(file) = hub.accounts_file.clone() else {
        return Err("no state dir: accounts can't be kept".into());
    };
    let p = adapters::provider(&c.kind).ok_or_else(|| format!("no provider {:?}", c.kind))?;
    let cfg = hub.config();
    let settled = p.settle(&c, &cfg);
    p.ready(&settled, &cfg).await?;
    let external = c.password_file.is_some() || c.password_command.is_some();
    let secret = if external {
        let kit = spectra_accounts::Account {
            name: c.name.clone(),
            kind: c.kind.clone(),
            fields: fields(&c),
            source: spectra_accounts::Source::App,
            locked: Vec::new(),
            adopted: false,
            prefs: Default::default(),
        };
        SecretRef::of(APP, &kit, "password", None)
            .resolve(&hub.secrets)
            .await
            .map_err(|e| e.to_string())?
    } else {
        password
    };
    if secret.is_empty() {
        return Err("a password is needed".into());
    }
    let remote = p
        .connect(&settled, &secret)
        .await
        .map_err(|e| match c.kind.as_str() {
            "proton" => adapters::proton::explain(&e),
            _ => e.to_string(),
        })?;
    remote.logout().await;
    if !external {
        spectra_secret::store_new(
            hub.secrets.as_ref(),
            &spectra_accounts::secret::key(APP, &c.name),
            &secret,
        )
        .await
        .map_err(|e| e.to_string())?;
    }
    let stored = Stored {
        name: c.name.clone(),
        kind: c.kind.clone(),
        adopted: false,
        fields: fields(&c),
    };
    store::edit(&file, |s| s.add(stored)).map_err(|e| e.kind().to_string())??;
    eprintln!("mail: account added");
    reload(hub);
    Ok(())
}

fn fields(c: &AccountConfig) -> spectra_accounts::Fields {
    let mut v = match serde_json::to_value(c) {
        Ok(serde_json::Value::Object(m)) => m,
        _ => Default::default(),
    };
    v.remove("name");
    v.remove("kind");
    v.retain(|_, x| !x.is_null() && x != &serde_json::Value::Array(Vec::new()) && x != "");
    v
}

pub async fn remove(hub: &Arc<Hub>, name: &str) -> Result<(), String> {
    let Some(live) = hub.live(name) else {
        return Err(format!("no account {name:?}"));
    };
    if live.account.managed {
        return Err("the config manages this account: remove it there".into());
    }
    let Some(file) = hub.accounts_file.clone() else {
        return Err("no state dir".into());
    };
    store::edit(&file, |s| s.remove(name)).map_err(|e| e.kind().to_string())?;
    if !live.secret.external() {
        let _ = hub.secrets.delete(&live.secret.key).await;
    }
    hub.store.lock().unwrap().remove_account(name);
    reload(hub);
    hub.changed(vec![name.to_string()]);
    Ok(())
}
