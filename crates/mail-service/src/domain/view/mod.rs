//! Views (M6): queries over every account. The unified ones by role, the
//! smart ones from the config, and an account's own mailbox.

use super::mailbox::Role;
use super::search::Query;

#[derive(Clone, Debug, PartialEq)]
pub enum View {
    /// A role in every account (`unified:inbox`, `unified:sent`, …).
    Unified(Role),
    /// Unread in every inbox.
    Unread,
    /// Flagged anywhere.
    Flagged,
    /// A smart view's query (`view:<n>`).
    Smart(Query),
    /// One mailbox: `<account>/<path>`.
    Mailbox { account: String, path: String },
}

/// The unified views the sidebar lists first: (id, name, icon).
pub const UNIFIED: [(&str, &str, &str); 5] = [
    ("unified:inbox", "Inbox", "inbox"),
    ("unread", "Unread", "mark_email_unread"),
    ("flagged", "Flagged", "flag"),
    ("unified:drafts", "Drafts", "draft"),
    ("unified:sent", "Sent", "send"),
];

/// A view id from the wire; `smart` are the config's views.
pub fn parse(id: &str, smart: &[spectra_mail_core::config::View]) -> Option<View> {
    if let Some(r) = id.strip_prefix("unified:") {
        return Role::parse(r).map(View::Unified);
    }
    match id {
        "unread" => return Some(View::Unread),
        "flagged" => return Some(View::Flagged),
        _ => {}
    }
    if let Some(n) = id.strip_prefix("view:") {
        let v = smart.get(n.parse::<usize>().ok()?)?;
        return Some(View::Smart(Query::parse(&v.query)));
    }
    let (account, path) = id.split_once('/')?;
    (!account.is_empty() && !path.is_empty()).then(|| View::Mailbox {
        account: account.into(),
        path: path.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids() {
        assert_eq!(
            parse("unified:inbox", &[]),
            Some(View::Unified(Role::Inbox))
        );
        assert_eq!(parse("unread", &[]), Some(View::Unread));
        assert_eq!(
            parse("work/Folders/Trips", &[]),
            Some(View::Mailbox {
                account: "work".into(),
                path: "Folders/Trips".into()
            })
        );
        let smart = [spectra_mail_core::config::View {
            name: "x".into(),
            query: "is:unread account:work".into(),
        }];
        assert!(matches!(parse("view:0", &smart), Some(View::Smart(_))));
        assert_eq!(parse("view:1", &smart), None);
        assert_eq!(parse("nope", &[]), None);
    }
}
