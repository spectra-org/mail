//! Mailboxes and labels (M6): one model for every provider. A mailbox is
//! a label of kind `folder` (a mail is in exactly one) or `tag` (any
//! number); its role says what it means across providers.

mod manage;

pub use manage::{BoxRules, Plan, editable, plan_create, plan_rename, separator, subtree, without};
pub use spectra_mail_core::model::Role;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelKind {
    Folder,
    Tag,
    /// One of the provider's own sorting categories (Proton's, M24): a
    /// mail is in at most one, besides its folder.
    Category,
}

impl LabelKind {
    pub fn as_str(self) -> &'static str {
        match self {
            LabelKind::Folder => "folder",
            LabelKind::Tag => "tag",
            LabelKind::Category => "category",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mailbox {
    pub account: String,
    /// The provider's path (`INBOX`, `Folders/Trips`).
    pub path: String,
    /// What the user sees.
    pub name: String,
    pub role: Role,
    pub kind: LabelKind,
    /// The provider can't hold mail in it (an IMAP `\Noselect` parent).
    pub selectable: bool,
}

impl Mailbox {
    pub fn id(&self) -> String {
        format!("{}/{}", self.account, self.path)
    }
}

/// A role from the server's SPECIAL-USE attributes (`\Sent`, …), else from
/// well-known names; `None`: an ordinary folder.
pub fn role_of(path: &str, attributes: &[String]) -> Role {
    for a in attributes {
        let r = match a.to_ascii_lowercase().as_str() {
            "\\sent" => Role::Sent,
            "\\drafts" => Role::Drafts,
            "\\trash" => Role::Trash,
            "\\junk" => Role::Spam,
            "\\archive" => Role::Archive,
            "\\all" => Role::All,
            "\\flagged" => Role::Starred,
            _ => continue,
        };
        return r;
    }
    let leaf = path
        .rsplit(['/', '.'])
        .next()
        .unwrap_or(path)
        .to_ascii_lowercase();
    if path.eq_ignore_ascii_case("INBOX") {
        return Role::Inbox;
    }
    match leaf.as_str() {
        "sent" | "sent mail" | "sent items" | "sent messages" => Role::Sent,
        "drafts" | "draft" => Role::Drafts,
        "trash" | "deleted" | "deleted items" | "deleted messages" | "bin" => Role::Trash,
        "spam" | "junk" | "junk e-mail" | "junk mail" => Role::Spam,
        "archive" | "archives" => Role::Archive,
        "all mail" | "all" => Role::All,
        "starred" | "flagged" => Role::Starred,
        _ => Role::Custom,
    }
}

/// The order the sidebar lists an account's mailboxes in: roles first,
/// then folders and tags by name.
pub fn sort_key(m: &Mailbox) -> (u8, u8, String) {
    let r = match m.role {
        Role::Inbox => 0,
        Role::Starred => 1,
        Role::Drafts => 2,
        Role::Sent => 3,
        Role::Archive => 4,
        Role::All => 5,
        Role::Spam => 6,
        Role::Trash => 7,
        Role::Custom => 8,
    };
    let k = match m.kind {
        LabelKind::Folder => 0,
        LabelKind::Tag => 1,
        LabelKind::Category => 2,
    };
    (r, k, m.name.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_from_special_use_then_names() {
        assert_eq!(role_of("Gesendet", &["\\Sent".into()]), Role::Sent);
        assert_eq!(role_of("INBOX", &[]), Role::Inbox);
        assert_eq!(role_of("Junk", &[]), Role::Spam);
        assert_eq!(role_of("Archive", &[]), Role::Archive);
        assert_eq!(role_of("Folders/Trips", &[]), Role::Custom);
        assert_eq!(role_of("INBOX.Sent Items", &[]), Role::Sent);
    }
}
