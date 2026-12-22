//! Bridge's IMAP tree onto the domain's labels (M6): `Folders/x` are
//! folders, `Labels/x` tags; Starred (the flagged flag) and All Mail hold
//! copies and are left out; the parents hold no mail.

use crate::adapters::imap::folders;
use crate::domain::mailbox::{LabelKind, Role};

pub fn map(path: &str, attrs: &[String]) -> Option<(Role, LabelKind, String)> {
    if let Some(name) = path.strip_prefix("Folders/") {
        return Some((Role::Custom, LabelKind::Folder, name.to_string()));
    }
    if let Some(name) = path.strip_prefix("Labels/") {
        return Some((Role::Custom, LabelKind::Tag, name.to_string()));
    }
    if matches!(path, "Folders" | "Labels" | "Starred" | "All Mail") {
        return None;
    }
    folders(path, attrs).filter(|(r, _, _)| !matches!(r, Role::All | Role::Starred))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridge_tree() {
        assert_eq!(
            map("Folders/Trips", &[]),
            Some((Role::Custom, LabelKind::Folder, "Trips".into()))
        );
        assert_eq!(
            map("Labels/Family", &[]),
            Some((Role::Custom, LabelKind::Tag, "Family".into()))
        );
        assert_eq!(map("Starred", &["\\Flagged".into()]), None);
        assert_eq!(map("All Mail", &["\\All".into()]), None);
        assert_eq!(map("Labels", &["\\Noselect".into()]), None);
        assert_eq!(
            map("Sent", &["\\Sent".into()]).map(|m| m.0),
            Some(Role::Sent)
        );
        assert_eq!(map("INBOX", &[]).map(|m| m.2), Some("Inbox".into()));
    }
}
