//! Senders and recipients as Contacts' people (M19): the name and photo a
//! row or a message shows, and the contact card. Mail's own copy of the
//! few shapes it reads from Contacts (apps share sockets, not crates).

use serde::{Deserialize, Serialize};

/// An address that belongs to a contact, as rows and messages carry it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContactRef {
    pub id: String,
    /// The contact's display name.
    pub name: String,
    /// The photo's thumbnail (a local file of Contacts); empty: none.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub photo: String,
}

/// Who a recipient is (`whom`, M22): a contact, or `None` a stranger.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Who {
    /// Lower case.
    pub address: String,
    pub contact: Option<ContactRef>,
}

/// One address of a contact on the card.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PersonAddress {
    pub value: String,
    /// `home`, `work`, … (lower case).
    pub kinds: Vec<String>,
}

/// The contact card of one address (`person`): known (a contact) or not.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Person {
    /// The address asked about, lower case.
    pub address: String,
    pub known: bool,
    /// The rest only when known.
    pub id: String,
    pub name: String,
    pub company: String,
    pub title: String,
    pub photo: String,
    /// `<account>/<book>`.
    pub book: String,
    /// Its book can be written (Add to existing may pick it).
    pub writable: bool,
    pub emails: Vec<PersonAddress>,
}

/// Splits a header name for a new contact: "Maya Lindqvist" → (Maya,
/// Lindqvist), "Lindqvist, Maya" → (Maya, Lindqvist), one word → given
/// only; a name that is the address (or empty) gives none.
pub fn split_name(name: &str, address: &str) -> (String, String) {
    let n = name.trim().trim_matches('"').trim();
    if n.is_empty() || n.eq_ignore_ascii_case(address.trim()) || n.contains('@') {
        return (String::new(), String::new());
    }
    if let Some((family, given)) = n.split_once(',') {
        return (given.trim().into(), family.trim().into());
    }
    match n.rsplit_once(' ') {
        Some((given, family)) => (given.trim().into(), family.trim().into()),
        None => (n.into(), String::new()),
    }
}

/// The address of "Name <address>" (or the bare address), lower case.
pub fn address_of(mailbox: &str) -> String {
    let m = mailbox.trim();
    let a = match (m.rfind('<'), m.ends_with('>')) {
        (Some(i), true) => &m[i + 1..m.len() - 1],
        _ => m,
    };
    a.trim().to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_for_a_new_contact() {
        let s = |n: &str| split_name(n, "x@y.z");
        assert_eq!(s("Maya Lindqvist"), ("Maya".into(), "Lindqvist".into()));
        assert_eq!(s("Anna Maria Weiss"), ("Anna Maria".into(), "Weiss".into()));
        assert_eq!(s("Lindqvist, Maya"), ("Maya".into(), "Lindqvist".into()));
        assert_eq!(s("\"Elena Rossi\""), ("Elena".into(), "Rossi".into()));
        assert_eq!(s("noreply"), ("noreply".into(), String::new()));
        assert_eq!(s("x@y.z"), (String::new(), String::new()));
        assert_eq!(s(" "), (String::new(), String::new()));
    }

    #[test]
    fn addresses_of_mailboxes() {
        assert_eq!(address_of("Maya <Maya@Example.org>"), "maya@example.org");
        assert_eq!(address_of(" ana@example.org "), "ana@example.org");
    }
}
