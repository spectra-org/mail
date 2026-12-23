//! Client → service messages.

use serde::{Deserialize, Serialize};

use super::{PickKind, Role};
use crate::model::Draft;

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
    /// A folder (`kind` `folder`, inside `parent`: a mailbox id, or at the
    /// top: "") or a label (`tag`) of `account` (M24); a new label goes on
    /// `label_ids` (conversations, as `label` with `whole`) at once.
    CreateBox {
        #[serde(default)]
        seq: u64,
        account: String,
        kind: String,
        #[serde(default)]
        parent: String,
        name: String,
        #[serde(default)]
        label_ids: Vec<String>,
    },
    /// Renames a folder or label (a mailbox id); `parent` moves a folder
    /// (a mailbox id, "" the top; absent: where it is).
    RenameBox {
        #[serde(default)]
        seq: u64,
        id: String,
        name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parent: Option<String>,
    },
    /// Deletes a folder (with its subfolders) or a label, held like a move
    /// (`undo`).
    DeleteBox {
        #[serde(default)]
        seq: u64,
        id: String,
    },
    /// Unread conversations per shown category tab of an inbox view (M24
    /// CT2a): `tabs`.
    Tabs {
        #[serde(default)]
        seq: u64,
        view: String,
    },
    /// Moves conversations (each row stands for its own) to a Proton
    /// category (`primary`, `social`, …; M24 CT2a): received mail only,
    /// held for the undo window like a move: `done`.
    Categorize {
        #[serde(default)]
        seq: u64,
        ids: Vec<String>,
        category: String,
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
    /// The contact card of an address (M19): `person`.
    Person {
        #[serde(default)]
        seq: u64,
        address: String,
    },
    /// Who the compose window's recipients are (M22): `whom`.
    Whom {
        #[serde(default)]
        seq: u64,
        addresses: Vec<String>,
    },
    /// A new contact from the header's name and the address, in Contacts'
    /// default book: `person_added`.
    PersonAdd {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        name: String,
        address: String,
    },
    /// The address as one more of contact `id`: `person_added`.
    PersonAddTo {
        #[serde(default)]
        seq: u64,
        id: String,
        address: String,
    },
    /// Takes an add back: the new contact deleted (`created`), else the
    /// address removed from `id`: `done`.
    PersonUndo {
        #[serde(default)]
        seq: u64,
        id: String,
        address: String,
        created: bool,
    },
    /// Contacts' people matching `query` (Add to existing): `people`.
    PersonSearch {
        #[serde(default)]
        seq: u64,
        query: String,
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
    /// A remembered setting (`sidebar`, `view`, …).
    SetPref {
        #[serde(default)]
        seq: u64,
        key: String,
        value: serde_json::Value,
    },
    /// The misspelled words of a draft's text in the configured languages (`spelled`).
    Spell {
        #[serde(default)]
        seq: u64,
        text: String,
    },
    /// Suggestions for one word from the configured languages (`suggestions`).
    Suggest {
        #[serde(default)]
        seq: u64,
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
        /// What the new mail starts with (`compose`).
        #[serde(flatten)]
        new: super::NewMail,
    },
    Status {
        #[serde(default)]
        seq: u64,
    },
    Quit,
}
