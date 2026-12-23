//! What the service sends its clients: accounts, the sidebar's views and
//! mailboxes, list rows, conversations and bodies. Plain data; the domain
//! behind it is the service's.

use serde::{Deserialize, Serialize};

/// A mailbox's (or folder label's) meaning across providers (M6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Inbox,
    Sent,
    Drafts,
    Trash,
    Spam,
    Archive,
    All,
    Starred,
    /// A folder or label of your own.
    Custom,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Inbox => "inbox",
            Role::Sent => "sent",
            Role::Drafts => "drafts",
            Role::Trash => "trash",
            Role::Spam => "spam",
            Role::Archive => "archive",
            Role::All => "all",
            Role::Starred => "starred",
            Role::Custom => "custom",
        }
    }

    pub fn parse(s: &str) -> Option<Role> {
        [
            Role::Inbox,
            Role::Sent,
            Role::Drafts,
            Role::Trash,
            Role::Spam,
            Role::Archive,
            Role::All,
            Role::Starred,
            Role::Custom,
        ]
        .into_iter()
        .find(|r| r.as_str() == s)
    }
}

/// How the service reaches an account now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    #[default]
    Connecting,
    Online,
    /// Not reachable; the cache still reads (the error says why).
    Offline,
    /// The password was refused or is missing: sign in again.
    SignIn,
    /// Sync is off for it.
    Off,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AccountInfo {
    pub name: String,
    /// `imap` or `proton`.
    pub kind: String,
    pub address: String,
    /// Every address it sends from (the address first, then the aliases).
    pub identities: Vec<String>,
    #[serde(default)]
    pub display_name: String,
    /// A theme role name (`mauve`): the chip in unified lists.
    pub colour: String,
    pub status: Status,
    /// Why it is offline (no message text, no addresses).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub error: String,
    /// Managed by the config (shown locked).
    #[serde(default)]
    pub managed: bool,
    /// Unread in its inbox.
    pub unread: u32,
    /// Messages waiting in the outbox (changes and sends not yet done).
    #[serde(default)]
    pub pending: u32,
    #[serde(default)]
    pub signature: String,
    /// How it signs in: `password` (the keyring) or `file` (a password file
    /// or command, changed in the config).
    #[serde(default)]
    pub auth: String,
    /// `needed`: no password, or the server refused it (sign in).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub login: String,
    /// What you may make in it (M24).
    #[serde(default)]
    pub manage: BoxCaps,
    /// The IMAP server (the app only; empty for a host).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub host: String,
}

/// What an account lets you make and change (M24): folders of your own,
/// nested, and labels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoxCaps {
    pub folders: bool,
    pub nest: bool,
    pub labels: bool,
}

/// A connection test (the accounts kit's `check`): `problem` is a kit
/// kind (`auth`, `tls`, `connection`, `timeout`, `server`, `no_bridge`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Check {
    pub account: String,
    pub ok: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub problem: String,
    /// What answered (`IMAP`, `Proton Mail Bridge`).
    #[serde(default)]
    pub server: String,
    #[serde(default)]
    pub latency_ms: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MailboxInfo {
    /// `<account>/<path>`.
    pub id: String,
    pub account: String,
    /// The provider's path (`INBOX`, `Folders/Trips`).
    pub path: String,
    /// The name shown (the path's last part).
    pub name: String,
    pub role: Role,
    /// `folder` (a mail is in one) or `tag` (any number, Proton's labels).
    pub kind: String,
    pub unread: u32,
    pub total: u32,
}

/// A sidebar entry over every account: the unified views and your own.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ViewInfo {
    /// `unified:inbox`, `unread`, `flagged`, `unified:drafts`,
    /// `unified:sent`, `view:<n>`; a mailbox's view is its id.
    pub id: String,
    pub name: String,
    /// A Material Symbols name.
    pub icon: String,
    pub unread: u32,
}

/// One list row: a conversation's newest mail in the view.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Row {
    /// The newest message's id (`<account>:<n>`).
    pub id: String,
    pub account: String,
    pub thread: String,
    pub from_name: String,
    pub from_addr: String,
    pub subject: String,
    pub snippet: String,
    /// Seconds since the epoch.
    pub date: i64,
    pub unread: bool,
    pub flagged: bool,
    pub attachments: bool,
    /// Messages in the conversation.
    pub count: u32,
    /// Whom it went to (the first recipient, "+N" for more): the Sent and
    /// Drafts lists show it instead of the sender.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub to: String,
    /// Has a draft (a reply being written).
    #[serde(default)]
    pub draft: bool,
    /// Its labels (M16): the ids of the tag mailboxes holding a mail of it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<String>,
    /// Its Proton category (`primary`, `social`, …; M24): the newest
    /// mail's; "" without.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub category: String,
    /// The first recipient's address (for `to`'s contact).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub to_addr: String,
    /// The sender as one of Contacts' people (M19), and the first recipient.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact: Option<crate::people::ContactRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_contact: Option<crate::people::ContactRef>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Attachment {
    pub name: String,
    pub mime: String,
    pub size: u64,
}

/// A mail's body as the window draws it (M9): the text, and the
/// sanitised, themed HTML when it has one.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Body {
    pub text: String,
    /// Sanitised: no scripts, no remote URL unless allowed.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub html: String,
    /// Remote images and styles held back.
    #[serde(default)]
    pub blocked: u32,
    /// This sender's remote content is allowed.
    #[serde(default)]
    pub allowed: bool,
    /// The look the HTML is in (M14): `themed` (a plain mail in the theme's
    /// colours), `designed` (its own colours, on its paper), `adapted` (a
    /// designed mail recoloured to the theme, backgrounds and text together)
    /// or `original`.
    #[serde(default)]
    pub look: String,
    /// The mail paints its own backgrounds: `O` switches it between
    /// `designed` and `adapted` (a plain one: `themed` and `original`).
    #[serde(default)]
    pub designed: bool,
    /// The paper a designed or original mail is drawn on (`#rrggbb`); empty:
    /// the window's own surface.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub paper: String,
    /// The HTML's default text colour (`#rrggbb`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ink: String,
    /// Not fetched yet (offline and not in the cache).
    #[serde(default)]
    pub missing: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub account: String,
    pub from_name: String,
    pub from_addr: String,
    /// The start of its text (when the body was fetched once).
    #[serde(default)]
    pub snippet: String,
    pub to: Vec<String>,
    #[serde(default)]
    pub cc: Vec<String>,
    pub subject: String,
    pub date: i64,
    pub unread: bool,
    pub flagged: bool,
    pub message_id: String,
    #[serde(default)]
    pub references: Vec<String>,
    /// A draft (in Drafts, not sent): the window offers to continue it.
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    /// Its labels (M16): tag mailbox ids.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<String>,
    /// The body when asked (the newest and unread ones of a thread).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Body>,
    /// Its sender and recipients who are Contacts' people (M19), by lower
    /// case address.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub contacts: std::collections::BTreeMap<String, crate::people::ContactRef>,
}

/// What a new mail or a reply carries to `send`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Draft {
    pub account: String,
    /// The from-address (one of the account's identities).
    pub from: String,
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    pub subject: String,
    pub text: String,
    /// The message replied to or forwarded (its id), for the headers.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub reply_to: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub forward_of: String,
    /// A saved draft's key (its Message-ID); empty: not saved yet.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub draft_id: String,
    /// Files to attach (paths the service reads).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<String>,
    /// Groups of Contacts (CG3), sent as their members.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<crate::recipients::GroupRecipient>,
}

/// What Add account found for an address.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Found {
    /// `imap` or `proton`.
    pub kind: String,
    /// Where it came from: `known`, `ispdb`, `autoconfig`, `srv`, `guess`.
    pub source: String,
    /// The provider's name when known (`Fastmail`).
    #[serde(default)]
    pub provider: String,
    pub imap: Option<crate::config::Server>,
    pub smtp: Option<crate::config::Server>,
    /// The sign-in name pattern's result (the address, or its local part).
    pub username: String,
    /// What is still needed: `password`, `bridge_password`, `servers`.
    pub needs: Vec<String>,
    /// A note for the page (an app password is needed, Bridge must run…).
    #[serde(default)]
    pub note: String,
}

/// A conversation to open: a notification's mail.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Opened {
    pub account: String,
    pub thread: String,
    /// The message's wire id.
    pub id: String,
}
