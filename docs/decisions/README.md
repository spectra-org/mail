# Mail's decisions

Decisions that concern Mail only, numbered M1, M2, …; the project's shared history and the template are in [the shell's `docs/decisions`](https://github.com/spectra-org/shell/tree/master/docs/decisions). Status and source words as there (`proposed`, `accepted`, `researching`, …; `you` = the owner's words, `inferred` = the agent's reading). Research behind them: `../research.md`. Mockups: `../designs/`.

| # | Decision | Status |
| --- | --- | --- |
| M1 | [The app and its parts: service, window, shell bits, mail-core](M1-app-parts.md) | proposed |
| M2 | [Providers: a mail domain with ports, one adapter per provider](M2-providers.md) | proposed |
| M3 | [Proton: through Bridge, set up from the app; the API directly only after a spike](M3-proton.md) | proposed |
| M4 | [Accounts: many at once, kit accounts, keyring, OAuth2, autodetect](M4-accounts.md) | proposed |
| M5 | [Storage, sync and search: SQLite cache + FTS5, IDLE/CONDSTORE](M5-storage-sync-search.md) | proposed |
| M6 | [The mailbox model: labels in the core, unified and per-account views](M6-mailbox-model.md) | proposed |
| M7 | ["Not Thunderbird": the principles](M7-not-thunderbird.md) | proposed |

## Questions for you (all decisions)
1. Is your Proton plan paid (Mail Plus, Unlimited, …)? Bridge needs one (M3).
2. Which other accounts will you add first: a plain IMAP one, Gmail, Outlook, Fastmail? (Order of adapters after IMAP/SMTP + Proton, M2.)
3. Do you want PGP for non-Proton accounts (sign/encrypt with your own keys), or is Proton's built-in encryption enough? (Later or never.)
4. HTML mail: plain text first with a sanitised "show formatted" (M7), or full HTML rendering from the start (a web view, heavier)?
5. What exactly do you hate about Thunderbird (M7 lists guesses)?
6. Layout pick: MW1–MW3, MA1–MA2, MR1–MR2, MC1–MC2, MS1–MS2 (`../designs/README.md`).
