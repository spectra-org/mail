# Research: Proton and the mail protocols (2026-12-22)

From public docs and source pages only; nothing was logged into or called. "Checked" = read on the page named; "inferred" = from memory or reasoning, verify before building on it.

## Proton

### A. Proton Mail Bridge (official)
- What: Proton's own local IMAP/SMTP server; it talks to Proton's API, decrypts and encrypts locally, and serves plain IMAP/SMTP to any client. GPL-3.0, Go; its IMAP server is Proton's `gluon` library (MIT). Checked: github.com/ProtonMail/proton-bridge, github.com/ProtonMail/gluon.
- Plans: paid only. Proton's plan pages list "email client support via IMAP/SMTP and Proton Mail Bridge" for Mail Plus and up, not for Free; the install page says Bridge takes "paid accounts". Checked: proton.me/support/proton-plans, proton.me/support/protonmail-bridge-install.
- Ports and TLS: IMAP 127.0.0.1:1143, SMTP 127.0.0.1:1025 by default (changeable), STARTTLS or SSL with a self-signed certificate; clients either trust the exported `cert.pem` (GUI "Export TLS certificates", the gRPC frontend's `ExportTLSCertificates`) or pin it. The IMAP/SMTP password is a generated **Bridge password**, not the Proton password. Checked (several client guides, the bridge gRPC docs).
- Headless: `protonmail-bridge --cli` (`-c`) is an interactive shell (`help` lists commands: login, info, change mode, ports, cert); `--noninteractive` runs it as a background service. The GUI is a separate frontend that drives Bridge over a local **gRPC** API (inferred from the source layout `internal/frontend/grpc`; not a documented, stable API).
- Keychain: Bridge needs one; on Linux secret-service (GNOME Keyring, KeePassXC) or `pass`. Checked (repo README).
- Mapping: Proton labels show as IMAP folders under `Labels/`, Proton folders under `Folders/`; system folders All Mail, Inbox, Drafts, Sent, Starred, Archive, Spam, Trash; a labelled message appears in both its folder and its label. "Combined addresses" (default: all addresses in one mailbox tree) or "split addresses" (one IMAP account per address). Checked: proton.me/support/labels-in-bridge, …/difference-combined-addresses-mode-split-addresses-mode.
- IMAP extensions (gluon): IDLE, MOVE, UIDPLUS, UNSELECT shown; no CONDSTORE/QRESYNC mentioned (assume none: resync by UID). Checked: gluon README.
- Nix: `protonmail-bridge` 3.27.1 in nixpkgs; a `services.protonmail-bridge` module (enable, package, path, logLevel) exists. Checked: search.nixos.org.
- Cost: one more process (Go, its own encrypted cache on disk, RAM in the low hundreds of MB, inferred), a first login in Bridge, two caches of the same mail (Bridge's and ours).

### B. Proton's API directly
- No public, documented mail API for third parties. Open source to read from: `go-proton-api` (MIT, Go, what Bridge uses), Bridge itself, the web clients.
- What a client must do (inferred from those sources): SRP-6a login with Proton's own parameters (`go-srp`), 2FA (TOTP, FIDO2), the mailbox password for two-password accounts, unlock the user's and each address's PGP keys, decrypt every message and attachment (OpenPGP), encrypt to Proton recipients and handle "send to outside" (plain, or password-protected), keep the event loop (`/events`) for sync, refresh tokens. **Human verification** (a captcha in a web view) can be asked at login and makes headless logins break.
- Rust: `proton-api-rs` (unofficial, by a Bridge developer; last release 0.14.0, 2023-09; SRP through Go bindings at first; README: "use at your own risk … account gets blocked"). Stale. `rpgp` (`pgp` crate) for OpenPGP is mature. Checked: lib.rs/crates/proton-api-rs.
- Others: hydroxide (Go, unofficial bridge; GitHub archived 2026-08, moved to Codeberg, "casually maintained", IMAP "work in progress, here be dragons"). Checked: github.com/emersion/hydroxide.
- Risks: unofficial and unannounced API changes, captcha at login, possible account flags for unusual clients (inferred, not stated in a ToS page read here), a large crypto surface to get right. Upside: no Bridge, maybe works for free plans (unverified: free accounts may be refused by the API too).

### C. Other
- Proton's own desktop app (Electron, the web app in a window): Linux in beta since 2024 (deb, rpm), paid plans. Not a client others can build on. Checked: news coverage 2024.
- Proton Import-Export: a one-off export tool, not a sync path.

## Generic protocols
- **IMAP4rev1/rev2** (RFC 3501/9051): IDLE (push on one selected mailbox per connection), MOVE, UIDPLUS, CONDSTORE/QRESYNC (RFC 7162: fast resync of flags and expunges; Fastmail and Dovecot have both, Gmail CONDSTORE only, inferred), SPECIAL-USE (RFC 6154: which folder is Sent, Trash…), Gmail's X-GM-EXT-1 (`X-GM-LABELS`, `X-GM-THRID`, `X-GM-MSGID`).
- **SMTP** submission (587 STARTTLS / 465 TLS), AUTH PLAIN/LOGIN/XOAUTH2.
- **JMAP** (RFC 8620/8621): one HTTP API for mail, threads, push (EventSource); Fastmail, Stalwart. Server-side threads and search.
- **OAuth2:** Gmail needs it (app passwords only with 2-step on), its `https://mail.google.com/` scope is "restricted": a public client ID needs Google's verification and a yearly security assessment, an unverified one is capped at 100 users and shows a warning (inferred, from Google's policy as known). Outlook.com/Microsoft 365: IMAP/SMTP with OAuth2 only (basic auth is off), an Azure app registration (a public client, no secret). Both: loopback redirect + PKCE.
- **Autodetect:** Thunderbird's autoconfig (ISPDB at autoconfig.thunderbird.net, `autoconfig.<domain>`, `/.well-known/autoconfig/`), RFC 6186 SRV (`_imaps._tcp`, `_submission._tcp`), MX lookups for hosted domains (Google, Microsoft), RFC 8620's `/.well-known/jmap`.

## Rust crates (inferred unless noted)
- IMAP: `async-imap` (tokio, used in production by Delta Chat; IDLE yes, CONDSTORE/QRESYNC by raw commands); `imap-codec`/`imap-types`/`imap-next` (sans-IO, fuzzed, NLnet-funded; `imap-client` from pimalaya on top).
- SMTP: `lettre` (async, XOAUTH2); `mail-send` (Stalwart).
- Parse/build: `mail-parser`, `mail-builder` (Stalwart; robust MIME, encodings).
- JMAP: `jmap-client` (Stalwart).
- OAuth2: `oauth2`. OpenPGP: `pgp` (rpgp), `sequoia-openpgp` (LGPL).
- HTML: `ammonia` (sanitise), then plain text or a small subset for QML; a web view only if needed.
- Store and search: SQLite (`rusqlite`) with FTS5 for search first; `tantivy` if FTS5 is too slow or too poor at ranking; maildir (`maildir` crate) or notmuch as a cache format are an option, not needed.
- Reference: pimalaya's `email-lib`/himalaya (IMAP, SMTP, maildir, notmuch, JMAP-ish) shows the shape of a provider-neutral backend; it reaches Proton through Bridge too.

## HTML mail (2026-12-22, for M9)
- **Quickshell and Qt WebEngine:** the pinned Quickshell 0.3.2 has no WebEngine initialisation (its binary names no WebEngine symbol; known pragmas there: `UseQApplication`, `NativeTextRendering`, `AppId`). `WebEngineView` in QML needs `QtWebEngineQuick::initialize()` before the application object exists (Qt docs), so a qs window cannot host it without a Quickshell change. Checked: the binary; doc.qt.io WebEngine pages.
- **litehtml:** a small C++ HTML/CSS engine (BSD), layout and drawing through a backend you supply; Qt Creator's help viewer uses it through QLiteHtml. Good at CSS2 and tables (what most mail HTML is), weak at flex/grid. Inferred (from memory), check in the spike.
- **How others do dark mode for HTML mail:** three behaviours: no change (Gmail web; Apple Mail for most HTML), partial inversion (light backgrounds darkened, dark text lightened, the rest kept: Outlook.com, Outlook apps, Gmail Android), full inversion (every colour: Outlook on Windows, Gmail iOS). Mails may bring their own dark styles via `color-scheme` / `@media (prefers-color-scheme)`; Apple Mail and Outlook.com honour them, Gmail strips them. Checked: Litmus, Campaign Monitor, freeCodeCamp guides.
