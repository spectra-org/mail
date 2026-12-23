//! The address book Mail asks (C1): completion, a group's members now,
//! which addresses were written to, and who a sender is (M19: names,
//! photos, the contact card, Add to contacts). The Contacts app over its
//! socket (`adapters/contacts`); without it, nothing (Mail completes from
//! the addresses it has seen and shows header names).

use spectra_mail_core::people::Person;
use spectra_mail_core::recipients::{Completion, Expanded};
use spectra_rt::BoxFuture;

/// An address that belongs to a contact (`lookup`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Known {
    /// Lower case.
    pub address: String,
    pub id: String,
    pub name: String,
    pub photo: String,
}

/// A `lookup`'s answer: the known addresses, and the Contacts process
/// that answered (a new one: whatever was kept is stale).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Looked {
    pub pid: u32,
    pub known: Vec<Known>,
}

/// What the held connection hears.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// Connected: this process, and whether it answers the card.
    Hello { pid: u32, card: bool },
    /// Contacts changed: ask again.
    Changed,
}

pub trait Directory: Send + Sync {
    /// Groups first, then people; `None` when no address book answers.
    fn complete<'a>(&'a self, query: &'a str, limit: u32)
    -> BoxFuture<'a, Option<Vec<Completion>>>;
    /// A group's members now (each one's preferred address).
    fn expand<'a>(&'a self, group: &'a str) -> BoxFuture<'a, Result<Expanded, String>>;
    /// Addresses a mail went to (completion ranks them higher).
    fn used(&self, addresses: Vec<String>) -> BoxFuture<'_, ()>;
    // M19's: by default none (no address book, or one too old).
    /// Which addresses are contacts; `None` when no address book answers
    /// it (none running, or one too old). Never starts one.
    fn lookup<'a>(&'a self, _: &'a [String]) -> BoxFuture<'a, Option<Looked>> {
        Box::pin(async { None })
    }
    /// One contact whole, as the card shows it.
    fn person<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Option<Person>> {
        Box::pin(async { None })
    }
    /// A new contact (given, family, address) in the default book: its id.
    fn create<'a>(
        &'a self,
        _: &'a str,
        _: &'a str,
        _: &'a str,
    ) -> BoxFuture<'a, Result<String, String>> {
        Box::pin(async { Err(NONE.to_string()) })
    }
    fn delete<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<(), String>> {
        Box::pin(async { Err(NONE.to_string()) })
    }
    fn add_address<'a>(&'a self, _: &'a str, _: &'a str) -> BoxFuture<'a, Result<(), String>> {
        Box::pin(async { Err(NONE.to_string()) })
    }
    fn remove_address<'a>(&'a self, _: &'a str, _: &'a str) -> BoxFuture<'a, Result<(), String>> {
        Box::pin(async { Err(NONE.to_string()) })
    }
    /// Holds a connection (starting the app once per run) and tells what
    /// it hears until it closes.
    fn listen<'a>(&'a self, _: &'a (dyn Fn(Heard) + Send + Sync)) -> BoxFuture<'a, ()> {
        Box::pin(std::future::pending())
    }
}

/// No address book.
pub struct NoDirectory;

const NONE: &str = "Contacts is not there";

impl Directory for NoDirectory {
    fn complete<'a>(&'a self, _: &'a str, _: u32) -> BoxFuture<'a, Option<Vec<Completion>>> {
        Box::pin(async { None })
    }
    fn expand<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Expanded, String>> {
        Box::pin(async { Err(NONE.to_string()) })
    }
    fn used(&self, _: Vec<String>) -> BoxFuture<'_, ()> {
        Box::pin(async {})
    }
}
