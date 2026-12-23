//! The adapters (M2). Providers are registered here, one line each:
//! adding one is a folder beside these and a line in `PROVIDERS`.

pub mod contacts;
pub mod discover;
pub mod imap;
pub mod net;
pub mod notify;
pub mod pictures;
pub mod portal;
pub mod proton;
pub mod smtp;
pub mod sqlite;

use crate::ports::provider::Provider;

/// Every provider kind, by its `kind` name.
pub static PROVIDERS: &[&dyn Provider] = &[&imap::ImapProvider, &proton::ProtonProvider];

pub fn provider(kind: &str) -> Option<&'static dyn Provider> {
    let kind = if kind.is_empty() { "imap" } else { kind };
    PROVIDERS.iter().copied().find(|p| p.kind() == kind)
}
