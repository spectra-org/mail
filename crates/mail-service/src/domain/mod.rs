//! The mail domain (M2): accounts, mailboxes and labels, messages, threads,
//! drafts, sync state, views and search. No I/O and no provider: adapters
//! map their world onto these types behind the ports.

pub mod account;
pub mod draft;
pub mod mailbox;
pub mod message;
pub mod search;
pub mod sync;
pub mod thread;
pub mod view;
