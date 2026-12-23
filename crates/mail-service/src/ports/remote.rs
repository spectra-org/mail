//! RemoteMail: one signed-in session with an account's server.

use spectra_rt::BoxFuture;

use super::Result;
use crate::domain::draft::Op;
use crate::domain::mailbox::Mailbox;
use crate::domain::sync::{Changes, SyncState};

/// What the provider can do; the domain asks this, never "which provider".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Capabilities {
    /// Flag changes since a modseq (CONDSTORE).
    pub condstore: bool,
    /// Push on a mailbox (IMAP IDLE).
    pub push: bool,
    /// A message moves in one step (MOVE); else copy and delete.
    pub moves: bool,
    /// The server keeps a copy of sent mail itself (Bridge, Gmail).
    pub saves_sent: bool,
}

pub trait RemoteMail: Send {
    fn capabilities(&self) -> Capabilities;

    /// Every mailbox and label, mapped onto the domain's (roles, kinds).
    fn mailboxes(&mut self) -> BoxFuture<'_, Result<Vec<Mailbox>>>;

    /// What changed in `mailbox` since `local` (None: everything).
    /// `known`: the UIDs we hold, to find the removed ones. Bodies of
    /// mail dated after `bodies_since` come along.
    fn changes<'a>(
        &'a mut self,
        mailbox: &'a str,
        local: Option<SyncState>,
        known: &'a [u32],
        bodies_since: i64,
    ) -> BoxFuture<'a, Result<Changes>>;

    /// One message's raw body; None when it is gone.
    fn body<'a>(&'a mut self, mailbox: &'a str, uid: u32)
    -> BoxFuture<'a, Result<Option<Vec<u8>>>>;

    /// A flag change or a move (never a send: that is the Sender's).
    fn apply<'a>(&'a mut self, op: &'a Op) -> BoxFuture<'a, Result<()>>;

    /// Stores a message in a mailbox (a copy of sent mail).
    fn append<'a>(
        &'a mut self,
        mailbox: &'a str,
        raw: &'a [u8],
        seen: bool,
    ) -> BoxFuture<'a, Result<()>>;

    /// Copies of our own drafts (by Message-ID) that the provider kept
    /// aside after refusing them go; how many went. Most keep nothing.
    fn tidy<'a>(&'a mut self, _drafts: &'a [String]) -> BoxFuture<'a, Result<usize>> {
        Box::pin(async { Ok(0) })
    }

    fn logout(self: Box<Self>) -> BoxFuture<'static, ()>;
}
