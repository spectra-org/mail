//! The service protocol: line JSON over the service's Unix socket
//! (`paths::socket`), every message an object with a `type`. See
//! docs/protocol.md.
//!
//! A client says `hello` with its role: the `app` (the Mail window) and the
//! `cli` get everything; a `host` (a shell piece, none yet: M1) gets the
//! accounts and counts only, never a sender, subject, address or body.

use serde::{Deserialize, Serialize};

use crate::model::{AccountInfo, CategoryInfo, Draft, Found, MailboxInfo, Message, Row, ViewInfo};

/// Bumped on any change a peer of another version could misread.
pub const VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    App,
    #[default]
    Cli,
    Host,
}

impl Role {
    pub fn sees_mail(self) -> bool {
        self != Role::Host
    }
}

/// What a `pick` asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PickKind {
    /// Files to attach, several at once.
    Open,
    /// Where to save one file.
    Save,
    /// A folder (to save every attachment in).
    Folder,
}

/// Client → service. A request carries a `seq` its answer brings back.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    Hello {
        #[serde(default)]
        client: String,
        #[serde(default)]
        role: Role,
    },
    /// A host says a screen is shared: the window hides senders and subjects.
    Host {
        sharing: bool,
    },
    /// The window's theme colours (`#rrggbb`), for the adapted HTML look.
    Theme {
        surface: String,
        text: String,
    },
    /// The sidebar: unified views, your views, each account's mailboxes.
    Tree {
        #[serde(default)]
        seq: u64,
    },
    /// A view's rows (newest first), or a search over every account when
    /// `query` is set (within the view).
    List {
        #[serde(default)]
        seq: u64,
        view: String,
        #[serde(default)]
        query: String,
        #[serde(default)]
        offset: u32,
        #[serde(default)]
        limit: u32,
    },
    /// A conversation: every message, bodies of the newest and the unread.
    Thread {
        #[serde(default)]
        seq: u64,
        account: String,
        thread: String,
    },
    /// One message's body (`original`: the HTML as sent; `remote`: its
    /// remote content this time, not remembered).
    Body {
        #[serde(default)]
        seq: u64,
        id: String,
        #[serde(default)]
        original: Option<bool>,
        #[serde(default)]
        remote: Option<bool>,
    },
    /// An attachment (`index`; None: all of them) into the cache, or saved to
    /// `save` (a file, or a folder for all): answered with `file`.
    Attachment {
        #[serde(default)]
        seq: u64,
        id: String,
        #[serde(default)]
        index: Option<usize>,
        #[serde(default)]
        save: Option<String>,
    },
    /// The desktop's file chooser (the XDG portal's FileChooser, so the
    /// desktop's own picker shows): files to attach (several), where to save
    /// one (`name` suggested), or a folder. `folder`: where it starts;
    /// `parent`: the window's handle, if it has one. Answered `picked` once
    /// it closes; the client's other requests go on meanwhile.
    Pick {
        #[serde(default)]
        seq: u64,
        kind: PickKind,
        #[serde(default)]
        title: String,
        #[serde(default)]
        name: String,
        #[serde(default)]
        folder: String,
        #[serde(default)]
        parent: String,
    },
    /// Read/unread and flagged, set at once and sent to the server after.
    Mark {
        #[serde(default)]
        seq: u64,
        ids: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        read: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        flagged: Option<bool>,
    },
    /// Moves to a role's mailbox (`archive`, `trash`, `spam`, `inbox`) or a
    /// mailbox id.
    Move {
        #[serde(default)]
        seq: u64,
        ids: Vec<String>,
        to: String,
        /// Each id stands for its whole conversation in its mailbox (a list row).
        #[serde(default)]
        whole: bool,
    },
    /// Labels on or off (M16): `label` is a tag mailbox's id of the mails'
    /// account; each id stands for its conversation in its mailbox with `whole`.
    Label {
        #[serde(default)]
        seq: u64,
        ids: Vec<String>,
        label: String,
        on: bool,
        #[serde(default)]
        whole: bool,
    },
    /// Takes back the last move while it is held (its undo window).
    Undo {
        #[serde(default)]
        seq: u64,
    },
    /// Sends (through the outbox: retried while offline).
    Send {
        #[serde(default)]
        seq: u64,
        draft: Draft,
    },
    /// Saves a draft (here at once, to Drafts through the outbox): `draft_saved`.
    SaveDraft {
        #[serde(default)]
        seq: u64,
        draft: Draft,
    },
    /// Discards a saved draft; saving it again soon takes that back.
    DiscardDraft {
        #[serde(default)]
        seq: u64,
        account: String,
        draft_id: String,
    },
    /// A saved draft (any client's) to edit: `draft_of`.
    OpenDraft {
        #[serde(default)]
        seq: u64,
        id: String,
    },
    /// Addresses seen in mail that start with `prefix` (name or address).
    Contacts {
        #[serde(default)]
        seq: u64,
        prefix: String,
    },
    /// Completion for an address field: Contacts' groups and people (when
    /// it answers), then addresses seen in mail: `completions`.
    Complete {
        #[serde(default)]
        seq: u64,
        query: String,
    },
    /// A group of Contacts, its members now: `expanded` (or `done` with
    /// the error when Contacts does not answer).
    Expand {
        #[serde(default)]
        seq: u64,
        group: String,
    },
    /// Fetches now (one account, or all).
    Sync {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        account: String,
    },
    /// Add account, step one: what an address needs.
    Discover {
        #[serde(default)]
        seq: u64,
        address: String,
    },
    /// Add account, last step: checks the sign-in, then keeps the account
    /// (accounts.json) and its password (the keyring, `mail/<name>`).
    AddAccount {
        #[serde(default)]
        seq: u64,
        account: crate::config::AccountConfig,
        #[serde(default)]
        password: String,
    },
    RemoveAccount {
        #[serde(default)]
        seq: u64,
        name: String,
    },
    /// A sign-in in steps (M12, a provider that offers one: Proton through
    /// Bridge): `account` a new account's form, or `name` an account to sign
    /// in again; `password` the account's own (passed on, never kept).
    /// Answered `sign_in_step` (`code`, `second_password`, `captcha` with
    /// `url`) or `done` (signed in and kept, or an error kind).
    SignIn {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        account: Option<crate::config::AccountConfig>,
        #[serde(default)]
        name: String,
        #[serde(default)]
        password: String,
    },
    /// The answer to a `sign_in_step`: `code` or `second_password`.
    SignInAnswer {
        #[serde(default)]
        seq: u64,
        name: String,
        #[serde(default)]
        code: String,
        #[serde(default)]
        second_password: String,
    },
    SignInAbort {
        #[serde(default)]
        seq: u64,
        name: String,
    },
    /// Test connection: signs in once and out, keeps nothing. `account`: a
    /// form (with `password`), else the kept account `name`. Answers `checked`.
    TestAccount {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        account: Option<crate::config::AccountConfig>,
        #[serde(default)]
        name: String,
        #[serde(default)]
        password: String,
    },
    /// Sign in again: checks the password, then keeps it in the keyring.
    LoginAccount {
        #[serde(default)]
        seq: u64,
        name: String,
        password: String,
    },
    /// Sign out: the keyring forgets its password (the account stays).
    LogoutAccount {
        #[serde(default)]
        seq: u64,
        name: String,
    },
    /// Remote content for a sender: allowed always, or not.
    AllowRemote {
        #[serde(default)]
        seq: u64,
        sender: String,
        allow: bool,
    },
    /// "Show original" (`O`) for a sender, remembered.
    Original {
        #[serde(default)]
        seq: u64,
        sender: String,
        on: bool,
    },
    /// A designed mail recoloured to the theme (`O` on a designed mail) for
    /// a sender, remembered.
    Adapt {
        #[serde(default)]
        seq: u64,
        sender: String,
        on: bool,
    },
    /// A remembered setting (`sidebar`, `spellcheck`, …).
    SetPref {
        #[serde(default)]
        seq: u64,
        key: String,
        value: serde_json::Value,
    },
    /// The misspelled words of a draft's text in `lang` (`spelled`).
    Spell {
        #[serde(default)]
        seq: u64,
        lang: String,
        text: String,
    },
    /// Suggestions for one word in `lang` (`suggestions`).
    Suggest {
        #[serde(default)]
        seq: u64,
        lang: String,
        word: String,
    },
    /// Adds a word to the personal dictionary (kept, every language).
    LearnWord {
        #[serde(default)]
        seq: u64,
        word: String,
    },
    /// The window is to show this (`compose` opens a new mail).
    Show {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        view: String,
        #[serde(default)]
        compose: bool,
        /// The new mail's recipients (`compose --to`).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        to: Vec<String>,
        /// A group of Contacts to write to (`compose --group <id>`).
        #[serde(default, skip_serializing_if = "String::is_empty")]
        group: String,
    },
    Status {
        #[serde(default)]
        seq: u64,
    },
    Quit,
}

/// Service → client.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMsg {
    Hello {
        version: u32,
        pid: u32,
        #[serde(default)]
        build: String,
        #[serde(default)]
        exe: String,
    },
    /// On connect and on every change: accounts, counts, remembered settings.
    State {
        state: State,
    },
    /// Mail changed (`accounts`: which): lists and threads are stale.
    Changed {
        accounts: Vec<String>,
    },
    Tree {
        seq: u64,
        views: Vec<ViewInfo>,
        mailboxes: Vec<MailboxInfo>,
    },
    List {
        seq: u64,
        view: String,
        query: String,
        rows: Vec<Row>,
        total: u32,
        /// An inbox view's categories with counts (M16), first page only; empty elsewhere.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        categories: Vec<CategoryInfo>,
    },
    Thread {
        seq: u64,
        account: String,
        thread: String,
        messages: Vec<Message>,
    },
    Body {
        seq: u64,
        id: String,
        body: crate::model::Body,
    },
    Found {
        seq: u64,
        found: Found,
    },
    /// A sign-in in steps needs this next: `code`, `second_password`,
    /// `captcha` (`url`: the page to solve it on).
    SignInStep {
        seq: u64,
        name: String,
        step: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        url: String,
    },
    DraftSaved {
        seq: u64,
        draft_id: String,
        id: String,
    },
    DraftOf {
        seq: u64,
        draft: crate::model::Draft,
    },
    /// "Name <address>", the most written to first.
    Contacts {
        seq: u64,
        contacts: Vec<String>,
    },
    /// The misspelled words: `[start, end)` in UTF-16 units of the text.
    Spelled {
        seq: u64,
        bad: Vec<[u32; 2]>,
    },
    Suggestions {
        seq: u64,
        words: Vec<String>,
    },
    Completions {
        seq: u64,
        items: Vec<crate::recipients::Completion>,
    },
    Expanded {
        seq: u64,
        expanded: crate::recipients::Expanded,
    },
    /// Where an attachment is now (the cache, or where it was saved).
    File {
        seq: u64,
        path: String,
    },
    /// The chooser closed: the picked `paths` (none: cancelled). `fallback`:
    /// the desktop has no portal chooser, the window shows its own dialog.
    Picked {
        seq: u64,
        paths: Vec<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        fallback: bool,
    },
    /// A test's result (`test_account`).
    Checked {
        seq: u64,
        check: crate::model::Check,
    },
    /// The window is to show this (`open`: that conversation, a
    /// notification's).
    Show {
        view: String,
        compose: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        to: Vec<String>,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        group: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        open: Option<crate::model::Opened>,
    },
    Done {
        seq: u64,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        error: String,
    },
    Bye,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub accounts: Vec<AccountInfo>,
    /// Unread in every inbox.
    pub unread: u32,
    /// A screen is shared: hide senders and subjects.
    pub sharing: bool,
    /// Remembered settings (`sidebar`, `spellcheck`: the language a draft
    /// switched to, …).
    pub prefs: serde_json::Map<String, serde_json::Value>,
    /// The config's window and HTML settings the window needs.
    pub window: crate::config::Window,
    pub html: crate::config::Html,
    pub views: Vec<crate::config::View>,
    pub keys: std::collections::BTreeMap<String, String>,
    pub compose: crate::config::Compose,
    pub spell: Spelling,
}

/// The compose window's spellcheck languages.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spelling {
    /// The one drafts use: the one picked last, else the config's first.
    pub language: String,
    /// What the switch offers: the config's, then every installed one.
    pub languages: Vec<String>,
    /// The ones with a dictionary installed.
    pub installed: Vec<String>,
}

impl State {
    /// The host's copy: counts only.
    pub fn for_host(&self) -> State {
        State {
            accounts: self
                .accounts
                .iter()
                .map(|a| AccountInfo {
                    name: a.name.clone(),
                    kind: a.kind.clone(),
                    colour: a.colour.clone(),
                    status: a.status,
                    unread: a.unread,
                    ..Default::default()
                })
                .collect(),
            unread: self.unread,
            sharing: self.sharing,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_shapes() {
        let m: ClientMsg =
            serde_json::from_str(r#"{"type":"list","view":"unified:inbox"}"#).unwrap();
        assert_eq!(
            m,
            ClientMsg::List {
                seq: 0,
                view: "unified:inbox".into(),
                query: String::new(),
                offset: 0,
                limit: 0
            }
        );
        let s = serde_json::to_string(&ServerMsg::Done {
            seq: 3,
            error: String::new(),
        })
        .unwrap();
        assert_eq!(s, r#"{"type":"done","seq":3}"#);
    }

    #[test]
    fn pick_shapes() {
        let m: ClientMsg = serde_json::from_str(
            r#"{"type":"pick","seq":4,"kind":"save","name":"plan.pdf","folder":"/home/me/Downloads"}"#,
        )
        .unwrap();
        assert_eq!(
            m,
            ClientMsg::Pick {
                seq: 4,
                kind: PickKind::Save,
                title: String::new(),
                name: "plan.pdf".into(),
                folder: "/home/me/Downloads".into(),
                parent: String::new(),
            }
        );
        let s = serde_json::to_string(&ServerMsg::Picked {
            seq: 4,
            paths: vec![],
            fallback: true,
        })
        .unwrap();
        assert_eq!(s, r#"{"type":"picked","seq":4,"paths":[],"fallback":true}"#);
        let s = serde_json::to_string(&ServerMsg::Picked {
            seq: 5,
            paths: vec!["/a".into()],
            fallback: false,
        })
        .unwrap();
        assert_eq!(s, r#"{"type":"picked","seq":5,"paths":["/a"]}"#);
    }

    #[test]
    fn a_host_sees_no_address() {
        let s = State {
            accounts: vec![AccountInfo {
                name: "work".into(),
                address: "me@work.example".into(),
                identities: vec!["me@work.example".into()],
                host: "imap.work.example".into(),
                unread: 3,
                ..Default::default()
            }],
            unread: 3,
            ..Default::default()
        };
        let t = serde_json::to_string(&s.for_host()).unwrap();
        assert!(!t.contains("work.example"), "{t}");
        assert!(t.contains("\"unread\":3"));
    }
}
