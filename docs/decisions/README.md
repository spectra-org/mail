# Mail's decisions

Decisions that concern Mail only, numbered M1, M2, …; the project's shared history and the template are in [the shell's `docs/decisions`](https://github.com/spectra-org/shell/tree/master/docs/decisions). Status and source words as there (`proposed`, `accepted`, `researching`, …; `you` = the owner's words, `inferred` = the agent's reading). Research behind them: `../research.md`. Mockups: `../designs/`.

| # | Decision | Status |
| --- | --- | --- |
| M1 | [The app and its parts: service, window, notifications only in the shell](M1-app-parts.md) | accepted |
| M2 | [Providers: a mail domain with ports, one adapter per provider; v1 IMAP/SMTP + Proton](M2-providers.md) | accepted |
| M3 | [Proton: through Bridge (PA1), Mail can run Bridge (optional)](M3-proton.md) | accepted |
| M4 | [Accounts: many at once, kit accounts, keyring, OAuth2, autodetect](M4-accounts.md) | accepted |
| M5 | [Storage, sync and search: SQLite cache + FTS5, IDLE/CONDSTORE](M5-storage-sync-search.md) | accepted |
| M6 | [The mailbox model: labels in the core, unified and per-account views](M6-mailbox-model.md) | accepted |
| M7 | ["Not Thunderbird": the principles](M7-not-thunderbird.md) | accepted |
| M8 | [The looks: MW1 with a collapsible sidebar, MA1, MR1, MC1 for replies, MS2](M8-looks.md) | accepted |
| M9 | [HTML mail: as close to the original as possible, themed dark/light](M9-html-mail.md) | accepted (its dark recolouring superseded by M14) |
| M10 | [Organising mail: drag and drop, folders, inbox filters](M10-organising-mail.md) | accepted (DD2, QF1); folders proposed |
| M11 | [Mail without Spectra: for friends on any desktop](M11-without-spectra.md) | proposed (2 in M21, 3 built) |
| M12 | [Proton sign-in in Mail: Mail drives Bridge over its gRPC (PA1b)](M12-proton-sign-in.md) | accepted |
| M13 | [Contacts in compose: completion and groups from the Contacts app (CG3)](M13-contacts.md) | accepted |
| M14 | [HTML colours and boxes: designed mail on its paper (HR1a) or adapted on demand (HR1c), plain mail themed, never unreadable; Load this time (RC1a); centred fixed columns](M14-html-colours.md) | accepted (its rich-text boxes and columns superseded by M15) |
| M15 | [An engine for HTML mail: litehtml in a QML plugin of our own](M15-html-engine.md) | accepted (built; find in a mail open) |
| M16 | [Inbox categories (parked: Bridge has none) and labels (Bridge's `Labels/` folders): LB1a chips and a picker](M16-categories-labels.md) | categories parked (you, 2026-12-23); LB1a built, proposed |
| M17 | [A refused Bridge login is tried again for 2 min before the sign-in banner (Bridge loads its users after its port opens)](M17-bridge-start.md) | done |
| M18 | [Drafts Bridge can take (only addresses in To/Cc/Bcc, the half-typed rest in private headers, the APPEND dated), a refused save not retried; Bridge's Recovered Messages hidden, our drafts' copies there removed](M18-draft-addresses.md) | accepted |
| M20 | [Quick actions on a mail row (RA1): read/unread, trash, archive, star on hover and on the open row after a key move; snooze left out](M20-row-actions.md) | done |
| M19 | [Senders as contacts: names and photos from Contacts, a contact card (CC1), Add to contacts (CA1); `lookup` and `add_address` on Contacts' socket](M19-contact-card.md) | accepted: CR1, CC1, CA1 (Contacts C3) |
| M21 | [Easy install: Mail brings Contacts (on by default), a NixOS module in both repos, no follows needed, Mail the mailto: handler](M21-easy-install.md) | accepted |
| M22 | [Recipients as contacts: chips with avatar and name in To/Cc/Bcc (RC1 picked)](M22-recipient-chips.md) | accepted |
| M23 | [Designed HTML mail is adapted to the theme by default (`[html] designed`, `O` remembered per sender either way)](M23-adapt-designed-by-default.md) | accepted |
| M24 | [Managing labels and folders (LM1: create in the picker, edit on the sidebar), Proton's own six categories (system labels 20–26: CS2 a small Bridge patch in Mail's package, CT2a tabs, drag onto a tab)](M24-labels-folders-categories.md) | accepted (LM1, CS2, CT2a + drag) |

Accepted (you, 2026-12-22: "build it. as a separate repo ofc"): the picked variants only; what is parked stays parked, PA2 stays `researching`.

## Picked so far (you, 2026-12-22)
- Looks (M8): MW1 with the sidebar collapsible to the rail (RL1a), MA1 (one account: SB1a), MR1, MC1 for replies (new mail in MC2's window), MS2 (no bar badge).
- Proton (M3): PA1 with Bridge; Mail can run Bridge, optional. Needs a paid Proton plan.
- Providers (M2): v1 IMAP/SMTP + Proton via Bridge; Gmail and Outlook next; JMAP later.
- HTML mail (M9): as close to the original as possible, themed dark/light like the shell (original/adapted: good); litehtml renders it in v1, no Quickshell fork.
- Proton plan: paid; Bridge's first sign-in via its CLI in a terminal now, PA1b later (M3).
- Notifications: sender and subject (M1).
- A checked budget (M7): window open under 1 s, under 150 MB with two accounts (numbers inferred), a probe in CI.
- Dimming images in dark mode: a setting, off by default (M9).
- Senders as contacts (M19, 2026-12-23): CR1 (photo and name in the row), CC1 (the popover card), CA1 (one-press Add with Undo).
- What to avoid (M7): huge, not configurable, settings that don't stick (spellcheck resetting).

## Later (parked)
- PGP for non-Proton accounts (you, 2026-12-22: "a nice idea maybe, but not right now").
- JMAP (Fastmail, Stalwart) adapter (M2).
- Proton's API directly, no Bridge (M3 PA2, researching).
- A web engine for HTML mail only through an upstream Quickshell contribution (a startup pragma that calls `QtWebEngineQuick::initialize()`), never a fork (you: "I don't want to fork Quickshell!") (M9 R1).

## Questions for you
None open right now; each decision's **Open** line lists the smaller ones.
