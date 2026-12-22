# M1 The app and its parts
Status: proposed · Source: you (2026-12-22: "an email client … multiple accounts supported at the same time with unified and separated inboxes, etc., a little like Thunderbird but I really hate Thunderbird") + inferred (the parts, following the apps' pattern).

**Decision (inferred):** a Spectra app like music and calendar, its own repo `spectra-org/mail`:
- `crates/mail-core` (`spectra-mail-core`): config types, wire types, the socket protocol (v1, `hello` with a `version`), paths and launch via `spectra-servicekit`; `MailInfo::for_host` (unread counts per account and total, sync state, no text). The shell depends on this only.
- `crates/mail-service` (`spectra-mail`): the service `serve` (sync, store, index, send, outbox), the CLI (`status`, `sync`, `login`, `accounts`, `app`), the domain and the provider adapters (M2).
- `shell/`: `modules/mail` (data: the service link, the views) and `designs/minimal/mail` (looks), the entry `mail-app.qml` (its own qs process via `spectra-qsapp`, like the calendar window).
- **In the shell** (shell repo, later): `crates/mail-client` (the daemon's side: counts only), a bar entry with an unread badge and a popout, new-mail notifications, a `spectra:mail` global for a bind, a launcher entry. Mode reactions: hidden while sharing, quiet in game mode.
- `nix/`: package, home-manager module, `programs.spectra.mail`.

**Flaws:** a fourth long-running service (with Bridge a fifth process for Proton). The window is QML: HTML mail is the hard part (M7). The shell's bar entry and notifications need a shell change and a release of mail-core first.
**Open:** does the service post notifications itself (like files) or through the daemon (counts only reach it, so the service must)? Proposed: the service posts them, with the sharing rule applied there.
