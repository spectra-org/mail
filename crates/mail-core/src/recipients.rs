//! Recipients from the Contacts app (C1, CG3): what completion offers and
//! a group as a compose window holds it. Mail reaches Contacts only over
//! its socket; these are Mail's own wire types for its clients.

use serde::{Deserialize, Serialize};

/// One completion row: a group of Contacts, a contact's address, or an
/// address only seen in mail.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Completion {
    /// `group`, `contact` or `seen`.
    pub kind: String,
    /// A group's id (for `expand`); empty otherwise.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub name: String,
    /// The address (empty for a group).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub address: String,
    /// A contact's photo thumbnail (a local file of Contacts); empty: none.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub photo: String,
    /// A group's members, and how many of them have an address.
    #[serde(skip_serializing_if = "is_zero")]
    pub members: u32,
    #[serde(skip_serializing_if = "is_zero")]
    pub with_email: u32,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

impl Completion {
    /// `Name <address>`, or the address alone.
    pub fn mailbox(&self) -> String {
        mailbox(&self.name, &self.address)
    }
}

/// `Name <address>`, or the address alone.
pub fn mailbox(name: &str, address: &str) -> String {
    if name.trim().is_empty() {
        address.to_string()
    } else {
        format!("{} <{address}>", name.trim())
    }
}

/// A group's members as Contacts expands it now.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Expanded {
    pub group: String,
    pub name: String,
    /// `Name <address>`, each member's preferred address, once.
    pub addresses: Vec<String>,
    /// Members without an address, by name.
    pub skipped: Vec<String>,
}

/// A group in a compose window (CG3): one chip, unfolded to drop people
/// for this mail. At send Mail asks Contacts again (the group as it is
/// now) and falls back to `members` when Contacts does not answer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GroupRecipient {
    pub id: String,
    pub name: String,
    /// The field it was put in: `to`, `cc` or `bcc`.
    pub field: String,
    /// Its members go to Bcc whatever the field (`[compose] group_bcc`,
    /// the chip's Send as Bcc).
    pub bcc: bool,
    /// The members' addresses when it was picked.
    pub members: Vec<String>,
    /// Addresses dropped for this mail.
    pub dropped: Vec<String>,
}
