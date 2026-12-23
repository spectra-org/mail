//! Proton Mail through Proton Mail Bridge (M3, PA1): the IMAP and SMTP
//! adapters pointed at Bridge on 127.0.0.1 (STARTTLS), trusting only the
//! certificate Bridge exported, with Bridge's folder tree mapped onto the
//! domain's labels. Bridge is found, or run when `[proton] bridge = "run"`.

pub mod bridge;
mod control;
pub mod labels;

#[cfg(test)]
pub use control::CERT_FOLDER_PREFIX;
pub use control::CONFIG_FILE;

use spectra_mail_core::Config;
use spectra_mail_core::config::{AccountConfig, Bridge, Security, Server};
use spectra_rt::BoxFuture;

use crate::adapters::imap::{Idle, ImapRemote};
use crate::adapters::net::pem;
use crate::ports::provider::Provider;
use crate::ports::push::Push;
use crate::ports::remote::RemoteMail;
use crate::ports::send::Sender;
use crate::ports::signin::SignIn;

/// Bridge's control, shared by every Proton account (one Bridge).
static CONTROL: std::sync::LazyLock<control::BridgeControl> =
    std::sync::LazyLock::new(control::BridgeControl::default);
use crate::ports::{RemoteError, Result};

/// Where Bridge (v3) keeps its certificate, under its config dir.
pub const BRIDGE_CERT: &str = "protonmail/bridge-v3/cert.pem";

fn bridge_cert() -> Option<String> {
    let dir = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|d| !d.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config"))
        })?;
    pem(&dir.join(BRIDGE_CERT).to_string_lossy())
}

pub struct ProtonProvider;

impl Provider for ProtonProvider {
    fn kind(&self) -> &'static str {
        "proton"
    }

    fn rules(&self) -> crate::domain::mailbox::BoxRules {
        crate::domain::mailbox::BoxRules {
            folders: Some("Folders"),
            labels: Some("Labels"),
            nest: true,
        }
    }

    fn settle(&self, a: &AccountConfig, cfg: &Config) -> AccountConfig {
        let mut a = a.clone();
        let server = |port, own: &Option<Server>| {
            own.clone().unwrap_or(Server {
                host: "127.0.0.1".into(),
                port,
                security: Security::Starttls,
            })
        };
        a.imap = Some(server(cfg.proton.imap_port, &a.imap));
        a.smtp = Some(server(cfg.proton.smtp_port, &a.smtp));
        a.tls_cert = a
            .tls_cert
            .as_deref()
            .and_then(pem)
            .or_else(|| pem(&cfg.proton.cert))
            .or_else(bridge_cert);
        a
    }

    fn needs_keyring(&self, cfg: &Config) -> bool {
        cfg.proton.bridge == Bridge::Run
    }

    fn ready<'a>(
        &'a self,
        a: &'a AccountConfig,
        cfg: &'a Config,
    ) -> BoxFuture<'a, std::result::Result<(), String>> {
        Box::pin(async move {
            let port = a.imap.as_ref().map_or(cfg.proton.imap_port, |s| s.port);
            if cfg.proton.bridge == Bridge::Run {
                bridge::RUNNER
                    .ensure(&cfg.proton.command, port, cfg.proton.categories.enable)
                    .await?;
            } else if !bridge::answers_soon(port).await {
                return Err("Proton Mail Bridge isn't running: let Mail start it ([proton] bridge = \"run\", the default; Nix: programs.spectra.mail.proton.runBridge = true)".into());
            }
            if a.tls_cert.is_none() {
                return Err(
                    "Bridge's certificate wasn't found: export it in Bridge, or set [proton] cert"
                        .into(),
                );
            }
            Ok(())
        })
    }

    fn connect<'a>(
        &'a self,
        a: &'a AccountConfig,
        secret: &'a str,
    ) -> BoxFuture<'a, Result<Box<dyn RemoteMail>>> {
        Box::pin(async move {
            let r = ImapRemote::open(a, secret, labels::map, true)
                .await?
                .aside(labels::RECOVERED);
            Ok(Box::new(r) as Box<dyn RemoteMail>)
        })
    }

    fn push<'a>(
        &'a self,
        a: &'a AccountConfig,
        secret: &'a str,
    ) -> BoxFuture<'a, Result<Option<Box<dyn Push>>>> {
        Box::pin(async move { Idle::open(a, secret).await })
    }

    fn sign_in(&self) -> Option<&dyn SignIn> {
        Some(&*CONTROL)
    }

    fn sender(&self, a: &AccountConfig, secret: &str) -> Box<dyn Sender> {
        Box::new(crate::adapters::smtp::Smtp::new(a, secret))
    }

    fn refusal_may_pass(&self) -> bool {
        true
    }
}

/// Bridge refused the Bridge password (not the Proton one).
pub fn explain(e: &RemoteError) -> String {
    match e {
        RemoteError::Auth => {
            "Bridge refused the password: sign in to Proton again (Accounts)".into()
        }
        e => e.to_string(),
    }
}

#[cfg(test)]
mod tests;
