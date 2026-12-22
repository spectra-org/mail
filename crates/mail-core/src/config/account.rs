//! One mail account's settings: what the config may declare and what the
//! app keeps in `mail/accounts.json` (the same shape). Never a password:
//! `password_file`, `password_command` or the keyring (`mail/<name>`).

use anyhow::bail;
use serde::{Deserialize, Serialize};

#[derive(
    Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq, Default, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Security {
    /// TLS from the first byte (IMAP 993, SMTP 465).
    #[default]
    Tls,
    /// Plain, then STARTTLS (IMAP 143, SMTP 587; Bridge).
    Starttls,
    /// No TLS at all: only to 127.0.0.1.
    None,
}

/// A server: host, port and how it is secured.
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Default, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Server {
    pub host: String,
    pub port: u16,
    pub security: Security,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Default, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct AccountConfig {
    /// 1-64 letters, digits, `.`, `_` or `-`.
    pub name: String,
    /// `imap` (IMAP + SMTP) or `proton` (through Proton Mail Bridge).
    pub kind: String,
    /// The address mail comes to (the first identity).
    pub address: String,
    /// Your name on mail you send.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// More addresses you send from with this account (aliases).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    /// The sign-in name; empty: the address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// IMAP; for `proton` Bridge's (127.0.0.1, `[proton] imap_port`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imap: Option<Server>,
    /// SMTP; for `proton` Bridge's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smtp: Option<Server>,
    /// A certificate (PEM) to trust instead of the system's: pinned, the
    /// only one accepted for this account (Bridge's, a self-signed server).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls_cert: Option<String>,
    /// The password from a file (sops-nix, agenix) instead of the keyring.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password_file: Option<String>,
    /// The password from a command's output instead of the keyring.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password_command: Option<String>,
    /// The chip colour in unified lists: a theme role (`mauve`, `teal`,
    /// `peach`, …); empty: the next one in order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colour: Option<String>,
    /// Appended to mail you write.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    /// The spellcheck language of drafts from this account (`en_GB`);
    /// empty: the system's. The window remembers what you pick.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spellcheck: Option<String>,
    /// Notify about new mail of this account (`[notifications]` decides
    /// where unset).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify: Option<bool>,
}

pub const KINDS: [&str; 2] = ["imap", "proton"];

impl AccountConfig {
    pub fn validate(&self) -> anyhow::Result<()> {
        if !spectra_accounts::store::valid_name(&self.name) {
            bail!(
                "name {:?}: 1-64 letters, digits, '.', '_' or '-'",
                self.name
            );
        }
        let kind = if self.kind.is_empty() {
            "imap"
        } else {
            &self.kind
        };
        if !KINDS.contains(&kind) {
            bail!("kind {:?}: one of {}", self.kind, KINDS.join(", "));
        }
        if !self.address.contains('@') {
            bail!("address {:?} is no mail address", self.address);
        }
        for s in [&self.imap, &self.smtp].into_iter().flatten() {
            if s.security == Security::None && !is_loopback(&s.host) {
                bail!("security = \"none\" only to 127.0.0.1 ({})", s.host);
            }
        }
        if kind == "imap" && (self.imap.is_none() || self.smtp.is_none()) {
            bail!("an imap account needs [imap] and [smtp] (host, port)");
        }
        Ok(())
    }

    /// The sign-in name.
    pub fn user(&self) -> &str {
        self.username
            .as_deref()
            .filter(|u| !u.is_empty())
            .unwrap_or(&self.address)
    }
}

pub fn is_loopback(host: &str) -> bool {
    matches!(host, "127.0.0.1" | "localhost" | "::1")
}
