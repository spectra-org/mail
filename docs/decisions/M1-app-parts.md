# M1 The app and its parts
Status: proposed · Source: you (2026-12-22: "an email client … multiple accounts supported at the same time with unified and separated inboxes, etc., a little like Thunderbird but I really hate Thunderbird"; "Shell no bar badge! MS2") + inferred (the parts, following the apps' pattern).

**Decision (inferred, except the shell's part):** a Spectra app like music and calendar, its own repo `spectra-org/mail`:
- `crates/mail-core` (`spectra-mail-core`): config types, wire types, the socket protocol (v1, `hello` with a `version`), paths and launch via `spectra-servicekit`. The window and the CLI use it.
- `crates/mail-service` (`spectra-mail`): the service `serve` (sync, store, index, send, outbox), the CLI (`status`, `sync`, `login`, `accounts`, `app`), the domain and the provider adapters (M2).
- `shell/`: `modules/mail` (data: the service link, the views) and `designs/minimal/mail` (looks), the entry `mail-app.qml` (its own qs process via `spectra-qsapp`, like the calendar window).
- `nix/`: package, home-manager module, `programs.spectra.mail`.

**In the shell: notifications only (MS2, you: no bar badge, no popout).** The service posts a notification per new mail (grouped per account; actions Archive, Mark read, Reply) to the session's notification server, which in Spectra is the daemon. The daemon already does what Mail needs there: popups held while sharing (the `privacy` mode, shell 029/127), DND, per-app rules (027). So **the shell needs no `mail-core` and no `mail-client` for now** (inferred): no Spectra code changes, no release coupling; a bind runs `spectra-mail app` (or the desktop entry), the launcher finds the desktop entry. `mail-core` stays the app's own crate, ready if a shell piece is wanted later (a lock-screen count, a widget).

**Flaws:** a fourth long-running service (Bridge a fifth process for Proton, M3). The notification history keeps senders and subjects like any app's notifications (the daemon's history, `notifications.json`). Without the shell, no count at a glance (you chose that). HTML mail in QML is the hard part (M7).
**Open:** a "sender only" notification setting (no subject in the history)? Notifications per account on/off and in which mailboxes (proposed: Inbox only, config per account).
