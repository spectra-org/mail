# Upstream: Proton's categories over IMAP

The text for an issue (and, if Proton wants it, a pull request) at
https://github.com/ProtonMail/proton-bridge. `categories.patch` applies to v3.27.1
(43b9237). Mail's owner files it; agents never do.

---

## Title

Expose message categories (Primary, Social, Promotions, …) as IMAP mailboxes

## Issue

Proton Mail sorts incoming mail into categories (Primary, Social, Promotions,
Newsletters, Transactions, Updates), and the web and mobile apps show them as
inbox tabs. Over Bridge an IMAP client can't see them, and it can't move a mail
to another category. `WantLabel` drops every system label it doesn't know, and
the category labels (ids 20–26) are among them.

So a desktop client has a flat inbox. It also can't train the sorter: moving a
mail to another category in the web app is the only way to correct it.

### Proposal

Serve each category as a mailbox under a `Categories/` placeholder, as
`Folders/` and `Labels/` are served:

| id | mailbox |
|----|---------|
| 24 | `Categories/Primary` |
| 20 | `Categories/Social` |
| 21 | `Categories/Promotions` |
| 22 | `Categories/Updates` |
| 23 | `Categories/Forums` (legacy; the apps show it within Primary) |
| 25 | `Categories/Newsletters` |
| 26 | `Categories/Transactions` |

The names are fixed in English and chosen by id, so a client can rely on them.
The mailboxes are `\Noinferiors`, and Bridge refuses to create, rename or
delete them.

The operations follow the web app's semantics (WebClients
`store/mailbox/locationHelpers.ts`, `applyLabelToMessage` with
`isTargetACategory`):

- **COPY into a category** is the label call: the server swaps the category,
  and the message keeps its folder (Inbox included) and its labels.
- **MOVE into a category** labels only and never unlabels the source. Inbox to
  Promotions leaves the mail in Inbox. A MOVE between two categories expunges
  the source.
- **MOVE out of a category into a folder** moves the mail to the folder and
  keeps its category, so the source is not expunged.
- **STORE/EXPUNGE out of a category** (a plain removal) is refused. Proton has
  no "uncategorised" state.
- **APPEND into a category** is refused.

The change sits behind an opt-in (`PROTON_BRIDGE_CATEGORIES=1` in the patch;
upstream it could be a setting next to "Show All Mail"). Without it nothing
changes, and existing clients are not surprised by new mailboxes. Turning it on
needs a resync (Repair) to fill the new mailboxes.

### Open questions for Proton

- Does the message-level `PUT mail/v4/messages/label` accept a category id, and
  does it drop the previous category, as the conversation-level call the web
  app uses does? The patch relies on that. (go-proton-api has no
  conversation-level label call.)
- Should the category's `Display` / `Notify` settings (`core/v4/labels?Type=4`)
  hide a mailbox or set an attribute? The patch serves all of them and leaves
  that to the client.

## Pull request text (if wanted)

**imapservice: serve message categories as `Categories/*` mailboxes (opt-in)**

- `categories.go`: the ids, the fixed names, `CategoriesEnabled()` (the
  environment variable; to be replaced by a user setting) and
  `moveMessagesWithCategory`.
- `WantLabel` keeps the category ids when enabled. `GetMailboxName` and
  `newSystemMailboxCreatedUpdate` name them `Categories/<Name>`, and the sync
  adds the `Categories` placeholder (`\Noselect`).
- The connector refuses create, rename, delete, append and plain removal for
  categories. MOVE into or out of one goes through `moveMessagesWithCategory`
  (label only; expunge the source only between two categories).
- Tests: `categories_test.go` (off by default, the names and attributes, every
  move, every refusal) with a recording `APIClient`. The package's tests pass
  with and without the variable.

Not tested against the live API: whoever reviews this at Proton can check the
open question above on a test account.
