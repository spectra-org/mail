//! The mail config: mail.toml's keys, or the `[mail]` table of Spectra's
//! config.toml (`file` says which). Looks and behaviour only: accounts the
//! config declares are optional and locked in the app, their secrets come
//! from a file, a command or the keyring, never from here (M4).

pub mod account;
pub mod file;
mod organise;
mod parts;

use anyhow::bail;
use serde::{Deserialize, Serialize};

pub use account::{AccountConfig, Security, Server};
pub use file::{Source, load, source};
pub use organise::{Categories, Category, Labels};
pub use parts::{
    Bridge, Compose, Decorations, DesignedLook, Discover, Html, HtmlLook, Notifications, Proton,
    Sidebar, Sync, View, Window,
};

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Default, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Use the mail app (on where it is installed unless set).
    pub enable: bool,
    /// Whether `enable` was in the file (read, never written).
    #[serde(skip)]
    #[schemars(skip)]
    pub enable_set: bool,
    /// Accounts the config declares (optional): shown "managed by config",
    /// their fields locked. Accounts added in the window or with
    /// `spectra-mail login` live in the app's state instead.
    pub accounts: Vec<AccountConfig>,
    pub sync: Sync,
    pub notifications: Notifications,
    pub window: Window,
    pub html: Html,
    pub proton: Proton,
    pub discover: Discover,
    pub compose: Compose,
    pub labels: Labels,
    pub categories: Categories,
    /// Your own smart views under the unified ones, each a search query
    /// (`from:`, `to:`, `is:unread`, `is:flagged`, `has:attachment`,
    /// `in:`, `account:`, words).
    pub views: Vec<View>,
    /// Keys by action (`archive = "e"`): the window's defaults where unset.
    pub keys: std::collections::BTreeMap<String, String>,
}

impl Config {
    pub fn validate(&self) -> anyhow::Result<()> {
        if !(1..=3650).contains(&self.sync.bodies_days) {
            bail!("mail: sync.bodies_days must be 1-3650");
        }
        if !(1..=1440).contains(&self.sync.poll_minutes) {
            bail!("mail: sync.poll_minutes must be 1-1440");
        }
        if self.proton.imap_port == 0 || self.proton.smtp_port == 0 {
            bail!("mail: proton ports must not be 0");
        }
        for (i, a) in self.accounts.iter().enumerate() {
            a.validate()
                .map_err(|e| anyhow::anyhow!("mail: accounts[{i}]: {e}"))?;
            if self.accounts[..i].iter().any(|b| b.name == a.name) {
                bail!("mail: accounts: {:?} twice", a.name);
            }
        }
        if self
            .views
            .iter()
            .any(|v| v.name.trim().is_empty() || v.query.trim().is_empty())
        {
            bail!("mail: views: a view needs a name and a query");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
