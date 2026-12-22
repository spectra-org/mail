# Spectra Mail

Mail for the Spectra desktop: many accounts at once, one unified inbox and each account's own folders and labels, Proton Mail included. Keyboard-first, calm, set up declaratively. **Not built yet:** this repo holds the decisions (`docs/decisions/`) and the mockups (`docs/designs/`).

The plan in short (all `proposed`):
- One service (`spectra-mail`) that syncs every account, keeps a local cache and index, and sends; its own window; the shell shows an unread count and new-mail notifications (M1).
- A provider-neutral mail domain with ports; each provider (IMAP/SMTP, Proton, JMAP, Gmail, Outlook) is one adapter folder (M2).
- Proton through Proton Mail Bridge first, set up from the app; Proton's API directly only after a spike (M3).
- Accounts in the app's state (the kit's accounts), secrets in the keyring, OAuth2 for Gmail and Outlook (M4).

## How it works now
Nothing is built. Read `docs/decisions/README.md` first.

## Licence
GPL-3.0-only, like the other Spectra repos. Shared code will come from the [kit](https://github.com/spectra-org/kit).
