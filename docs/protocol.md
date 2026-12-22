# Mail service protocol (v1)

Line JSON over `$XDG_RUNTIME_DIR/spectra-mail.sock` (or `<SPECTRA_SOCKET>-mail`); every message an object with a `type`. Types: `crates/mail-core/src/protocol.rs`, the data in `crates/mail-core/src/model.rs`.

- The service sends `hello` (`version` 1, `pid`, `build`, `exe`) on connect. A client answers `hello` with `client` and `role`: `app` (the Mail window), `cli` (the default) or `host` (a shell piece; none yet, M1). The `state` comes after the client's `hello` (never before: a host never sees the full one) and on every change.
- `state`: `accounts` (`name`, `kind` `imap`|`proton`, `address`, `identities`, `display_name`, `colour` (a theme role name), `status` `connecting`|`online`|`offline`|`sign_in`|`off`, `error`, `managed` (declared in the config), `unread` (its inbox), `pending` (outbox entries), `spellcheck`, `signature`, `auth` `password`|`file`, `login` (`needed`: no password or a refused one), `host` (the IMAP server)), `unread` (every inbox), `sharing`, `prefs` (what the window remembers: `sidebar`, `view`, `spellcheck:<account>`, …), `window`, `html`, `views`, `keys` (the config's). A host gets the accounts' names, kinds, colours, statuses and counts only: never an address.
- Requests carry a `seq`; the answer brings it back (`done` with `error` when refused).
  - `tree` → `tree` (`views`: `id`, `name`, `icon`, `unread`; `mailboxes`: `id` `<account>/<path>`, `account`, `path`, `name`, `role` `inbox`|`sent`|`drafts`|`trash`|`spam`|`archive`|`all`|`starred`|`custom`, `kind` `folder`|`tag`, `unread`, `total`).
  - `list` (`view`: `unified:<role>`, `unread`, `flagged`, `view:<n>` (the config's views), or a mailbox id; `query`; `offset`; `limit`, 0: 100) → `list` (`rows`: a conversation's newest mail in the view: `id` `<account>:<n>`, `account`, `thread`, `from_name`, `from_addr`, `subject`, `snippet`, `date` (s), `unread`, `flagged`, `attachments`, `count`; `total`). The query: words, `from:`, `to:`, `subject:`, `is:unread|read|flagged`, `has:attachment`, `in:<role or mailbox>`, `account:`, `after:`/`before:` (YYYY-MM-DD), quotes for phrases. With `in:` or `account:` it looks everywhere, not only in the view.
  - `thread` (`account`, `thread`) → `thread` (`messages`, oldest first: `id`, `account`, `from_name`, `from_addr`, `snippet`, `to`, `cc`, `subject`, `date`, `unread`, `flagged`, `message_id`, `references`, `attachments` (`name`, `mime`, `size`), `body` for the newest and the unread ones).
  - `body` (`id`, `original`: optional, the HTML as sent) → `body` (`text`; `html`: sanitised, no scripts, every remote URL held back unless the sender is allowed, colours adapted to the window's theme unless `look` is `original`; `blocked`: remote images and styles held back; `allowed`; `look` `adapted`|`original`; `missing`: offline and not cached). Fetched from the server when not cached.
  - `attachment` (`id`, `index`: one, else all; `save`: a file, or a folder): fetched on demand, written into `$XDG_CACHE_HOME/spectra/mail/attachments` (0600; the name made safe), or saved there; answered with `file` (`path`).
  - `mark` (`ids`, `read`, `flagged`; either optional), `move` (`ids`, `whole`: each id stands for its conversation in its mailbox, `to`: `archive`, `trash`, `spam`, `inbox` or a mailbox id): at once in the cache, then to the server through the outbox (a move after 6 s, its undo window). `undo`: takes back the last move while it waits; `gone` after. `send` (`draft`: `account`, `from` (one of its identities), `to`, `cc`, `bcc`, `subject`, `text`, `reply_to` or `forward_of` (a message id)): into the outbox; sent when the account is online, a copy kept in Sent (unless the provider keeps one itself). `done` says it is queued, or why not (no recipient, not your address).
  - `sync` (`account`; empty: all): fetch now.
  - `discover` (`address`) → `found` (`kind`, `source` `known`|`ispdb`|`autoconfig`|`srv`|`guess`, `provider`, `imap`, `smtp` (`host`, `port`, `security` `tls`|`starttls`|`none`), `username`, `needs` (`password`, `bridge_password`, `servers`), `note`). Asks Thunderbird's ISPDB only with `[discover] ispdb` on (the default; only the domain is sent).
  - `test_account` (`account`: a form as in mail.toml with `password`, else `name`: a kept account) → `checked` (`check`: `account`, `ok`, `problem` (a kind, below), `server` `IMAP`|`Proton Mail Bridge`, `latency_ms`): signs in and out, keeps nothing.
  - `add_account` (`account`: as in mail.toml, `password`): signs in once to check, then keeps the account (`mail/accounts.json`) and its password (the keyring, `mail/<name>`; not when the account names a `password_file` or `password_command`). `remove_account` (`name`): one added in the window (the config's are refused); its cache and keyring entry go too.
  - `login_account` (`name`, `password`): Sign in again (checked first, then the keyring). `logout_account` (`name`): the keyring forgets the password; the account stays and says `login: needed`. Neither for a password file or command (`not_keyring`).
  - Errors of these (`done.error`) are the accounts kit's kinds: `bad_name`, `taken`, `auth`, `tls`, `connection`, `timeout`, `server`, `no_bridge`, `no_password`, `keyring`, `store`, `not_keyring`, `not_found`; else a sentence (a form the config rules refuse).
  - `allow_remote` (`sender`, `allow`), `original` (`sender`, `on`): remembered per sender. `set_pref` (`key`: `sidebar`, `view`, `list_width`, `reader_width`, `compose_width`, `compose_height`, `spellcheck:<account>`; `value`, null removes it). `theme` (`surface`, `text`: `#rrggbb`; no answer): the window's colours, for the adapted look.
  - `show` (`view`, `compose`): every `app` client gets `show` (with `open`: `account`, `thread`, `id`, the conversation to open, from a notification's click); one that says `hello` later gets the last one.
  - `host` (`sharing`; a host's only request besides `sync`): a screen is shared; the window hides senders, subjects and addresses.
- Unasked: `changed` (`accounts`): mail changed there (a sync, a mark, a move); lists and threads are stale. `bye` when the service stops (`quit`).
- Notifications are not on the socket: new mail goes to the session's notification server (`org.freedesktop.Notifications`, desktop entry `spectra-mail`), the newest unread one's sender and subject and "and n more", with Open (its click: the window opens on that mail, started if needed), Mark read and Archive (`[notifications] buttons`, on; off for servers that open on a click only without buttons, such as Caelestia's).

## Examples

```
→ {"type":"hello","client":"window","role":"app"}
← {"type":"state","state":{"accounts":[{"name":"work","kind":"imap","address":"me@work.example","identities":["me@work.example"],"colour":"teal","status":"online","unread":2,…}],"unread":2,…}}
→ {"type":"list","seq":1,"view":"unified:inbox","query":"from:nadia is:unread"}
← {"type":"list","seq":1,"view":"unified:inbox","query":"from:nadia is:unread","rows":[…],"total":1}
→ {"type":"mark","seq":2,"ids":["work:17"],"read":true}
← {"type":"done","seq":2}
← {"type":"changed","accounts":["work"]}
```
