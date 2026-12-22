//! The address book Mail asks (C1): completion, a group's members now,
//! and which addresses were written to. The Contacts app over its socket
//! (`adapters/contacts`); without it, nothing (Mail completes from the
//! addresses it has seen).

use spectra_mail_core::recipients::{Completion, Expanded};
use spectra_rt::BoxFuture;

pub trait Directory: Send + Sync {
    /// Groups first, then people; `None` when no address book answers.
    fn complete<'a>(&'a self, query: &'a str, limit: u32)
    -> BoxFuture<'a, Option<Vec<Completion>>>;
    /// A group's members now (each one's preferred address).
    fn expand<'a>(&'a self, group: &'a str) -> BoxFuture<'a, Result<Expanded, String>>;
    /// Addresses a mail went to (completion ranks them higher).
    fn used(&self, addresses: Vec<String>) -> BoxFuture<'_, ()>;
}

/// No address book.
pub struct NoDirectory;

impl Directory for NoDirectory {
    fn complete<'a>(&'a self, _: &'a str, _: u32) -> BoxFuture<'a, Option<Vec<Completion>>> {
        Box::pin(async { None })
    }
    fn expand<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Expanded, String>> {
        Box::pin(async { Err("Contacts is not there".to_string()) })
    }
    fn used(&self, _: Vec<String>) -> BoxFuture<'_, ()> {
        Box::pin(async {})
    }
}
