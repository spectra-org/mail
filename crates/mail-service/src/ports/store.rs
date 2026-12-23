//! MailStore: the local cache (M5). The service owns it; the window asks
//! the service, never the store.

use spectra_mail_core::model::{MailboxInfo, Row};

use crate::domain::draft::Op;
use crate::domain::mailbox::Mailbox;
use crate::domain::message::{Envelope, Flags};
use crate::domain::search::Query;
use crate::domain::sync::{Changes, SyncState};
use crate::domain::view::View;

/// A message as the store keeps it.
#[derive(Clone, Debug, PartialEq)]
pub struct Stored {
    /// The store's id (the wire id is `<account>:<id>`).
    pub id: i64,
    pub thread: String,
    pub envelope: Envelope,
    pub has_raw: bool,
}

/// An outbox entry.
#[derive(Clone, Debug, PartialEq)]
pub struct Pending {
    pub id: i64,
    pub account: String,
    pub op: Op,
    pub tries: u32,
    /// Not sent before this (unix seconds; 0: at once): a move's undo window.
    pub due: i64,
}

pub trait MailStore: Send {
    fn mailboxes(&self, account: Option<&str>) -> Vec<Mailbox>;
    /// The account's mailboxes as the server has them now (others go,
    /// with their mail).
    fn put_mailboxes(&mut self, account: &str, boxes: &[Mailbox]);
    /// A box renamed here at once (M24), its children (`from` + `sep`) and
    /// mail along; `name` the shown name.
    fn rename_mailbox(&mut self, account: &str, from: &str, to: &str, sep: char, name: &str);
    fn mailbox_infos(&self) -> Vec<MailboxInfo>;

    fn sync_state(&self, account: &str, mailbox: &str) -> Option<SyncState>;
    fn uids(&self, account: &str, mailbox: &str) -> Vec<u32>;
    /// Applies one sync; returns the store ids of the new messages.
    fn apply(&mut self, account: &str, mailbox: &str, changes: &Changes) -> Vec<i64>;

    fn rows(&self, view: &View, query: &Query, offset: u32, limit: u32) -> (Vec<Row>, u32);
    fn thread(&self, account: &str, thread: &str) -> Vec<Stored>;
    fn message(&self, id: i64) -> Option<Stored>;
    fn raw(&self, id: i64) -> Option<Vec<u8>>;
    fn put_raw(&mut self, id: i64, raw: &[u8]);
    /// Drops bodies of mail older than `before` (they come again on open).
    fn prune_bodies(&mut self, before: i64) -> usize;

    /// Local at once; the outbox takes it to the server.
    fn set_flags(&mut self, ids: &[i64], seen: Option<bool>, flagged: Option<bool>);
    /// Local at once: the messages leave their mailbox for `to`.
    fn move_local(&mut self, ids: &[i64], to: &str);
    /// The paths of the tag mailboxes holding a copy of a message (M16).
    fn labels_of(&self, account: &str, message_id: &str) -> Vec<String>;
    /// The paths of the category boxes holding a copy of a message (M24).
    fn categories_of(&self, account: &str, message_id: &str) -> Vec<String>;
    /// Unread conversations of the view per tab (M24): (name, count).
    fn unread_tabs(
        &self,
        view: &crate::domain::view::View,
        tabs: &[(String, crate::domain::search::Tab)],
    ) -> Vec<(String, u32)>;
    /// Local at once: a label on (a copy in the tag mailbox) or off.
    fn label_local(&mut self, ids: &[i64], tag: &str, on: bool);
    fn flags(&self, id: i64) -> Option<Flags>;

    /// Unread in the account's inbox.
    fn unread(&self, account: &str) -> u32;
    /// Unread per view id (`unified:inbox`, `unread`, …).
    fn view_unread(&self, view: &View) -> u32;

    fn outbox_push(&mut self, account: &str, op: &Op) -> i64;
    /// Like `outbox_push`, but not sent before `due` (unix seconds).
    fn outbox_hold(&mut self, account: &str, op: &Op, due: i64) -> i64;
    /// Drops an entry not sent yet; false when it is gone.
    fn outbox_cancel(&mut self, id: i64) -> bool;
    /// Puts messages back in `mailbox` with their old uids (an undone move).
    fn restore(&mut self, ids: &[(i64, u32)], mailbox: &str);
    /// Addresses seen (from and to) starting with `prefix` in the name or
    /// the address, the most frequent first: (name, address).
    fn contacts(&self, prefix: &str, limit: u32) -> Vec<(String, String)>;
    /// A draft saved here first (every older copy in its mailbox goes); its id.
    fn draft_local(&mut self, e: &Envelope, raw: &[u8]) -> i64;
    /// Every copy of a draft in `mailbox` goes (discarded or sent).
    fn draft_gone(&mut self, account: &str, mailbox: &str, message_id: &str);
    /// The Message-IDs of the drafts in this account's Drafts here.
    fn draft_ids(&self, account: &str) -> Vec<String>;
    fn outbox(&self, account: &str) -> Vec<Pending>;
    fn outbox_done(&mut self, id: i64);
    fn outbox_retry(&mut self, id: i64);

    fn remove_account(&mut self, account: &str);
}
