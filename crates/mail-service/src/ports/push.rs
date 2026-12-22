//! Push: "something changed" in a mailbox (IMAP IDLE); without it the
//! domain polls.

use std::time::Duration;

use spectra_rt::BoxFuture;

use super::Result;

pub trait Push: Send {
    /// Waits up to `timeout` for a change in `mailbox`: true when one came.
    fn wait<'a>(&'a mut self, mailbox: &'a str, timeout: Duration) -> BoxFuture<'a, Result<bool>>;
}
