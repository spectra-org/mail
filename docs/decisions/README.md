# Mail's decisions

Decisions that concern Mail only, numbered M1, M2, …; the project's shared history and the template are in [the shell's `docs/decisions`](https://github.com/spectra-org/shell/tree/master/docs/decisions). Status and source words as there (`proposed`, `accepted`, `researching`, …; `you` = the owner's words, `inferred` = the agent's reading). Research behind them: `../research.md`. Mockups: `../designs/`.

| # | Decision | Status |
| --- | --- | --- |
| M1 | [The app and its parts: service, window, notifications only in the shell](M1-app-parts.md) | proposed |
| M2 | [Providers: a mail domain with ports, one adapter per provider; v1 IMAP/SMTP + Proton](M2-providers.md) | proposed (v1 picked, you) |
| M3 | [Proton: through Bridge (PA1), Mail can run Bridge (optional)](M3-proton.md) | proposed (PA1 picked, you) |
| M4 | [Accounts: many at once, kit accounts, keyring, OAuth2, autodetect](M4-accounts.md) | proposed |
| M5 | [Storage, sync and search: SQLite cache + FTS5, IDLE/CONDSTORE](M5-storage-sync-search.md) | proposed |
| M6 | [The mailbox model: labels in the core, unified and per-account views](M6-mailbox-model.md) | proposed |
| M7 | ["Not Thunderbird": the principles](M7-not-thunderbird.md) | proposed |
| M8 | [The looks: MW1 with a collapsible sidebar, MA1, MR1, MC1 for replies, MS2](M8-looks.md) | proposed (picked, you) |
| M9 | [HTML mail: as close to the original as possible, themed dark/light](M9-html-mail.md) | proposed; renderer researching |

## Picked so far (you, 2026-12-22)
- Looks (M8): MW1 with the sidebar collapsible to MW2's rail, MA1, MR1, MC1 for replies (new mail in MC2's window), MS2 (no bar badge).
- Proton (M3): PA1 with Bridge; Mail can run Bridge, optional. Needs a paid Proton plan.
- Providers (M2): v1 IMAP/SMTP + Proton via Bridge; Gmail and Outlook next; JMAP later.
- HTML mail (M9): as close to the original as possible, themed dark/light like the shell.
- What to avoid (M7): huge, not configurable, settings that don't stick (spellcheck resetting).

## Later (parked)
- PGP for non-Proton accounts (you, 2026-12-22: "a nice idea maybe, but not right now").
- JMAP (Fastmail, Stalwart) adapter (M2).
- Proton's API directly, no Bridge (M3 PA2, researching).

## Questions for you
1. Bridge run by Mail: the first Proton sign-in through a terminal now and PA1b (on Mail's page) after a spike (proposed), or wait for PA1b (M3)?
2. Your Proton plan is paid? (Bridge needs Mail Plus or higher.)
3. HTML renderer after the spike: R2 litehtml (small, recommended to try first) or R1 a web engine (exact, big) (M9)? Dim images in dark mode?
4. A memory/start-time budget to hold Mail to (M7)?
5. Notifications: subject in them (and so in the shell's history), or sender only (M1)?
