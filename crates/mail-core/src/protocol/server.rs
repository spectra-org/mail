//! Service → client messages and the state the service sends.

use serde::{Deserialize, Serialize};

use crate::model::{AccountInfo, Found, MailboxInfo, Message, Row, ViewInfo};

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
    },
    /// Unread conversations per shown category tab (`primary`, …).
    Tabs {
        seq: u64,
        view: String,
        unread: std::collections::BTreeMap<String, u32>,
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
    /// The contact card of one address (M19).
    Person {
        seq: u64,
        person: crate::people::Person,
    },
    /// The addresses asked that Contacts answered (none without it).
    Whom {
        seq: u64,
        items: Vec<crate::people::Who>,
    },
    /// Added to Contacts: `created` a new contact, else the address added
    /// to contact `id` (Undo takes both back).
    PersonAdded {
        seq: u64,
        id: String,
        created: bool,
    },
    /// Contacts' people for Add to existing (`kind` `contact`, with `id`).
    People {
        seq: u64,
        items: Vec<crate::recipients::Completion>,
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
        #[serde(flatten)]
        new: super::NewMail,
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
    /// Remembered settings (`sidebar`, `view`, panel sizes).
    pub prefs: serde_json::Map<String, serde_json::Value>,
    /// The config's window and HTML settings the window needs.
    pub window: crate::config::Window,
    pub html: crate::config::Html,
    pub views: Vec<crate::config::View>,
    pub keys: std::collections::BTreeMap<String, String>,
    pub compose: crate::config::Compose,
    /// Label colours and the category tabs (M24).
    #[serde(default)]
    pub labels: crate::config::Labels,
    #[serde(default)]
    pub categories: crate::config::Categories,
    pub spell: Spelling,
    /// Contacts answers the contact card (M19: its hello lists `lookup`):
    /// else initials, header names and a card with Write, Copy and Search.
    pub contacts: bool,
}

/// The compose window's spellcheck languages.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spelling {
    /// The languages checked at once (a word is fine in any of them):
    /// `[compose] spellcheck`, else the system's.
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
