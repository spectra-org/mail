//! Bridge's IMAP tree onto the domain's labels (M6): `Folders/x` are
//! folders, `Labels/x` tags; `Categories/x` Proton's categories (Mail's patched
//! Bridge, M24); Starred (the flagged flag) and All Mail hold
//! copies and are left out, so is Gluon's Recovered Messages (M18); the
//! parents hold no mail.

use crate::adapters::imap::folders;
use crate::domain::mailbox::{LabelKind, Role};

/// Gluon's (Bridge's IMAP layer) local-only box for messages it could
/// not upload. Its only attribute is `\Noinferiors`, so the name tells it;
/// Gluon refuses any other mailbox named like it.
pub const RECOVERED: &str = "Recovered Messages";

pub fn map(path: &str, attrs: &[String]) -> Option<(Role, LabelKind, String)> {
    if let Some(name) = path.strip_prefix("Folders/") {
        return Some((Role::Custom, LabelKind::Folder, name.to_string()));
    }
    if let Some(name) = path.strip_prefix("Labels/") {
        return Some((Role::Custom, LabelKind::Tag, name.to_string()));
    }
    if let Some(name) = path.strip_prefix("Categories/") {
        return Some((Role::Custom, LabelKind::Category, name.to_string()));
    }
    if path.eq_ignore_ascii_case(RECOVERED) {
        return None;
    }
    if matches!(
        path,
        "Folders" | "Labels" | "Categories" | "Starred" | "All Mail"
    ) {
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
        // Mail's patched Bridge (M24 CS2): Proton's categories, not shown as boxes.
        assert_eq!(
            map("Categories/Promotions", &["\\Noinferiors".into()]),
            Some((Role::Custom, LabelKind::Category, "Promotions".into()))
        );
        assert_eq!(map("Categories", &["\\Noselect".into()]), None);
        assert_eq!(map("Recovered Messages", &["\\Noinferiors".into()]), None);
        assert_eq!(map("recovered messages", &[]), None);
        assert_eq!(
            map("Sent", &["\\Sent".into()]).map(|m| m.0),
            Some(Role::Sent)
        );
        assert_eq!(map("INBOX", &[]).map(|m| m.2), Some("Inbox".into()));
    }
}
