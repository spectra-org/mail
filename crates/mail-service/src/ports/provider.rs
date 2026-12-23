//! A provider kind (`imap`, `proton`): how its accounts sign in and which
//! RemoteMail, Push and Sender serve them. One per folder in `adapters/`.

use spectra_mail_core::Config;
use spectra_mail_core::config::AccountConfig;
use spectra_rt::BoxFuture;

use super::Result;
use super::push::Push;
use super::remote::RemoteMail;
use super::send::Sender;
use super::signin::SignIn;

pub trait Provider: Send + Sync {
    fn kind(&self) -> &'static str;

    /// The account with what the provider decides filled in (Bridge's
    /// servers and certificate for Proton).
    fn settle(&self, account: &AccountConfig, cfg: &Config) -> AccountConfig;

    /// Ready to connect, or why not (Bridge isn't running).
    fn ready<'a>(
        &'a self,
        account: &'a AccountConfig,
        cfg: &'a Config,
    ) -> BoxFuture<'a, std::result::Result<(), String>> {
        let _ = (account, cfg);
        Box::pin(async { Ok(()) })
    }

    /// `ready` starts a program that reads the keyring itself (Bridge):
    /// never while it is locked, also for an account signed in by a file.
    fn needs_keyring(&self, cfg: &Config) -> bool {
        let _ = cfg;
        false
    }

    fn connect<'a>(
        &'a self,
        account: &'a AccountConfig,
        secret: &'a str,
    ) -> BoxFuture<'a, Result<Box<dyn RemoteMail>>>;

    /// What its accounts let you make and change (M24); nothing by default.
    fn rules(&self) -> crate::domain::mailbox::BoxRules {
        crate::domain::mailbox::BoxRules::default()
    }

    /// A second session that waits for changes; None: poll.
    fn push<'a>(
        &'a self,
        account: &'a AccountConfig,
        secret: &'a str,
    ) -> BoxFuture<'a, Result<Option<Box<dyn Push>>>>;

    fn sender(&self, account: &AccountConfig, secret: &str) -> Box<dyn Sender>;

    /// Its server may refuse a good password for a while after it starts
    /// (Bridge before it has loaded its users): a refusal is tried again
    /// for `Hub::settle` before the account asks to sign in.
    fn refusal_may_pass(&self) -> bool {
        false
    }

    /// An interactive sign-in (M12) that ends with the login the servers
    /// take; None: the servers' own password is asked for.
    fn sign_in(&self) -> Option<&dyn SignIn> {
        None
    }
}
