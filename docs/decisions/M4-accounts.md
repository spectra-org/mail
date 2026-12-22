# M4 Accounts: many at once, kit accounts, keyring, OAuth2, autodetect
Status: proposed · Source: you (2026-12-22: "multiple accounts supported at the same time") + the project rule "config files are for looks and behaviour, not logins" (you, 2026-11-23) + inferred (the rest).

**Decision:**
- Accounts live in `<state>/mail/accounts.json` via `spectra-accounts` (store, watch, refs to secrets); config may declare accounts (merged, shown "managed by config"); `spectra-mail login <address>` and the window's Add account write the store and the keyring, never the config.
- Secrets via `spectra-secret`, keys `mail/<name>` (password, app password, Bridge password, OAuth2 refresh token). `password_file`/`password_command` for declarative setups.
- **Add account is one generic flow** (board MailAddAccount): the address, then **autodetect** (known providers by domain/MX: Proton, Gmail, Outlook, Fastmail; Thunderbird's autoconfig database and `autoconfig.<domain>`; RFC 6186 SRV; `/.well-known/jmap`), then only what is missing: a password, the OAuth2 page (on the user's press), Bridge's password, or the IMAP/SMTP fields by hand. Proton is one provider in that list, not a special path.
- Each account: a name, a colour (the chip in unified views), identities (from-addresses and aliases, signature), which mailboxes count as unread for the badge, sync on/off.
- OAuth2 (Gmail, Outlook): loopback redirect + PKCE; client ids in the build, overridable per account (`client_id`) for people who bring their own.

**Flaws:** Google's restricted mail scope: a shared client id needs Google's verification and a yearly assessment, unverified it shows a warning and caps users; bringing your own client id is clunky. The autoconfig lookup asks Thunderbird's ISPDB (a third-party request with the domain): make it a setting, on by default with the domain only (inferred).
**Open:** the colours: picked per account, or from the theme's accents in order? The shared `<state>/spectra/accounts.json` (174): mail has no account kind to share yet.
