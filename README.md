# Spectra Mail

Mail for the Spectra desktop: many accounts at once, one unified inbox and each account's own folders and labels, Proton Mail included. Keyboard-first, calm, set up declaratively. Works with or without the Spectra shell.

- One service (`spectra-mail serve`) syncs every account into a local cache (SQLite with full-text search), keeps an outbox for changes and sends, and posts new mail as notifications (M1, M5).
- A provider-neutral mail domain with ports; each provider is one adapter folder: IMAP/SMTP and Proton through Proton Mail Bridge (M2, M3).
- Its own window (MW1): sidebar (collapsible to a rail), list, conversation; inline replies, a compose window for new mail (M8).
- HTML mail sanitised by the service, remote content off until you allow a sender, colours adapted to the theme (M9).
- Accounts in the app's state, passwords in the keyring; the config can declare accounts too (M4).

## Use

```
spectra-mail app open            # the window (starts the service when none runs)
spectra-mail add you@example.org # add an account from a terminal (or Accounts › Add account in the window)
spectra-mail status              # accounts, their state, unread counts
spectra-mail search from:ana is:unread
```

Home-manager: `programs.spectra.mail.enable = true;` (the package, the user service `spectra-mail`, `~/.config/spectra/mail.toml` from `programs.spectra.mail.settings`). Proton: `programs.spectra.mail.proton.runBridge = true;` (the user service `spectra-mail-bridge`, Bridge with `--grpc --no-window`; Bridge needs a Secret Service keyring), then Accounts › Add account with your Proton address and password, the two-factor code when asked (M12). Without the unit Mail starts `protonmail-bridge` itself (`[proton] bridge = "run"`, the default).

Keys in the window: `j` `k` move, `Enter` open, `e` archive, `#` delete, `!` spam, `s` star, `u` unread, `r` `a` `f` reply / reply all / forward, `c` compose, `/` search, `b` sidebar, `O` original look, `g` sync now, `z` undo the last move, `Esc` back, clear the selection or close. Ctrl or Shift click selects rows.

## How it works now
- **Service:** `spectra-mail serve`, socket `$XDG_RUNTIME_DIR/spectra-mail.sock` (protocol: `docs/protocol.md`), state in `$XDG_STATE_HOME/spectra/mail/`: `mail.db` (the cache, 0600), `accounts.json`, `prefs.json` (what the window remembers). One worker per account signs in, syncs every mailbox (the inbox first; CONDSTORE when offered, UIDVALIDITY checked, removed mail found by UID), keeps bodies of the last `[sync] bodies_days` (90) and fetches older ones when opened, waits on IMAP IDLE (a second session) or polls every `[sync] poll_minutes` (5), and runs the outbox (flags, moves, sends; retried while offline). Marks and moves are local at once.
- **Providers:** `imap` (IMAP over TLS or STARTTLS; SMTP submission, our own small client so one pinned certificate works for both) and `proton` (the same against Bridge on 127.0.0.1:1143/1025, trusting only Bridge's certificate: `[proton] cert`, else Bridge's own `protonmail/bridge-v3/cert.pem`; Bridge's `Folders/` are folders, `Labels/` tags, Starred and All Mail left out as copies). `[proton] bridge = "run"` (default) starts the home-manager unit if there is one, else Bridge as a child (`--grpc --no-window`), never a second one; `"find"` only uses a running Bridge. **Signing in to Proton (M12)** happens in Add account: the Proton address and password, the two-factor code and the mailbox password when asked; Mail drives Bridge over its gRPC control and keeps only the Bridge password it hands out (keyring). The Proton password is never kept. Adding a provider: a folder under `crates/mail-service/src/adapters/` and a line in `adapters/mod.rs`.
- **Accounts:** one entry at the sidebar's foot opens the accounts kit's page, as in every Spectra app: the list, each account's detail (Test connection, Sign in, Sign out, Remove, its spellcheck language), Add account. **Add account** (there, or `spectra-mail add`): the address first; autodetect tries known providers (Proton, Fastmail, iCloud, Posteo, mailbox.org; Gmail and Outlook with a note), Thunderbird's ISPDB (`[discover] ispdb`, on; only the domain is sent), the domain's autoconfig file, RFC 6186 SRV records, then a guess to check. The service signs in once before it keeps anything.
- **Views:** unified Inbox, Unread, Starred, Drafts, Sent over every account (folders only: Proton's label copies are not counted twice), your `[[views]]` (a name and a query), each account's mailboxes. A conversation is one row (threads by References / In-Reply-To).
- **HTML (M9):** the service sanitises (ammonia: no scripts, forms, frames, handlers), inlines `cid:` images, holds back every remote image and style URL unless you allowed the sender, and in a dark theme moves light backgrounds and dark text in lightness only (OKLCH, hues kept); "show original" is remembered per sender. The window draws it as Qt rich text: **the litehtml renderer M9 names is not built yet**, so CSS layout is Qt's subset (tables, colours, fonts; no floats, no `opacity`, so `[html] dim_images` has no effect yet).
- **Attachments:** each one a chip under the mail (a thumbnail for pictures); a click fetches it on demand into `$XDG_CACHE_HOME/spectra/mail/attachments` (0600, the name made safe) and opens it: pictures in a preview over the window (Save, Open, Esc), other files with the desktop's app (`xdg-open`). The arrow saves one, Save all every file into a folder. Inline `cid:` pictures show inside the mail. Each mail is a card (MR1).
- **Writing (MC1/MC2):** a reply or forward inline under its conversation, a new mail in the compose window (From: any identity of any account; To, Cc, Bcc with completion from addresses seen in mail; files). A click anywhere in the text box types there; Ctrl+Enter sends.
- **Contacts (M13):** with the [Contacts](https://github.com/spectra-org/contacts) app installed, To, Cc and Bcc complete from its address books too, groups first (started on demand; else the addresses seen in mail). A group is one chip ("Family · 3 of 5 · Bcc"): unfold it to drop people for this mail and to see who has no address; it goes to Bcc unless `[compose] group_bcc = false` or Send as To. At Send Mail asks Contacts for the members again. `spectra-mail compose --to <address> --group <id>` opens a new mail filled in.
- **Drafts:** saved while you type (1.5 s after the last key): at once in the cache, then to the account's Drafts through the outbox (IMAP APPEND with `\Draft`, then the older copy with the same Message-ID is expunged, so the server holds one copy; Proton Bridge turns that into a draft update). Esc, closing the window, a quit or a crash keep it. A draft shows in its conversation (Continue, Discard); opened from Drafts it continues where it was written: a reply inline, a new mail in the compose window. Drafts from other clients open the same way. Discard is local at once and reaches the server after 6 s: Undo (`z`). Sending removes every copy of the draft.
- **Moving and filtering (M10):** drag a row (or the Ctrl/Shift-selected rows) onto a folder of the same account in the sidebar; other accounts' folders dim, a folded account unfolds when the drag rests on it, the list doesn't flick under a mouse drag (wheel and touchpad scroll). A move is local at once and waits 6 s in the outbox: Undo (`z`) takes it back before the server sees it. Quick filters over every view and search: All, Unread, Starred, Files, People (`is:person`: not a list or a machine, from the headers).
- **Notifications:** new unread mail in the `[notifications] mailboxes` (inbox) of each account, one per account and sync, sender and subject, through the session's notification server; never on an account's first sync. Its click opens Mail on that mail (started if needed); Mark read and Archive buttons unless `[notifications] buttons = false` (some servers, e.g. Caelestia's, open on a click only when there are no buttons).
- **Privacy:** logs carry counts and ids only. While a host says a screen is shared, the window hides senders, subjects and addresses.
- **Not yet:** server-side search for mail that isn't cached (search covers the cache), a spellchecker (the language per account is remembered, nothing underlines yet), Gmail/Outlook sign-in (OAuth2), JMAP, the litehtml renderer, a shell piece.

Details for contributors: `docs/details.md`. Decisions: `docs/decisions/README.md`.

## Without Spectra
Mail is its own app: the shell is optional (M11).
- **Install:** `nix run github:spectra-org/mail -- app open` to try it, `nix profile install github:spectra-org/mail` to keep it, or the home-manager module (`homeManagerModules.default`, `programs.spectra.mail.enable = true;`, no shell needed). Outside Nix there is no package yet (M11: a Flatpak).
- **Desktops:** any Wayland compositor (GNOME, KDE, sway, Hyprland, …) and X11. Where the compositor draws no title bar (GNOME) the window draws its own controls.
- **Look:** Spectra's `theme.json` when there is one, else the desktop's light or dark and accent colour (the portal), else Catppuccin Macchiato. `[theme] source` picks one.
- **Notifications:** any freedesktop notification server (GNOME, KDE, mako, dunst, swaync). Without the shell nothing hides them while you share your screen.
- **Passwords:** any Secret Service (GNOME Keyring, KWallet, KeePassXC); without one, an account's `password_file`.
- **Files and links:** open with the desktop's app through `xdg-open` (shipped; your session's own comes first). Attach and Save use the desktop's file chooser through the XDG portal (Spectra Files', GTK's, KDE's), Qt's own dialog without a portal (M11).
- **Proton:** Proton Mail Bridge is needed whatever the desktop (a paid plan, a keychain).

## Licence
GPL-3.0-only, like the other Spectra repos. Shared code comes from the [kit](https://github.com/spectra-org/kit).
