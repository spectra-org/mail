//! Notifications of new mail (M1): through the session's notification
//! server, which in Spectra is the daemon (it holds them while sharing).

use spectra_rt::BoxFuture;

#[derive(Clone, Debug, PartialEq)]
pub struct NewMail {
    pub account: String,
    /// The message's id, for the actions.
    pub id: String,
    pub from: String,
    pub subject: String,
    /// More than one: "and n more" (one notification per account and sync).
    pub more: u32,
    /// Mark read and Archive besides Open (`[notifications] buttons`).
    pub buttons: bool,
}

/// What the user did with a notification.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Open(String),
    Read(String),
    Archive(String),
}

/// Shows `n` and waits until it closes: what the user did with it, if anything.
pub trait Notifier: Send + Sync {
    fn notify<'a>(&'a self, n: &'a NewMail) -> BoxFuture<'a, Option<Action>>;
}
