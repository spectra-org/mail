# M7 "Not Thunderbird": the principles
Status: accepted · Source: you (2026-12-22: "a little like Thunderbird but I really hate Thunderbird"; asked what: "everything: that it's huge, not configurable, spellcheck resets every day, ...") + inferred (marked).

**What you hate (you):** it is **huge**; it is **not configurable**; **settings don't stick** (spellcheck resets every day); "everything".
**Likely too (inferred):** a cluttered window (toolbars, tabs, menus, spaces bar), a dated look that ignores the desktop's theme, slow start and indexing, popups and modal dialogs (account wizard, "are you sure", update nags), profiles and prefs.js, settings spread over many dialogs.

**Principles:**
- **Small and fast (you):** one service and one window, nothing else in the app (no calendar, chat, RSS, add-ons); opens on the local cache (M5), lists virtualised, sync in the background, never blocks the window. **A checked budget (you, 2026-12-22: "yes"; the numbers inferred):** the window open in under 1 s (from the command to the first list drawn, from the cache) and Mail (service + window) under 150 MB with two accounts. **How it is checked:** a probe (`tools/budget-probe`) runs the service and the window against two fake accounts (a fake IMAP server and a fake Bridge, a few thousand made-up mails) inside tools/sandbox, measures the time to the first drawn list and the RSS of both processes, and fails above the budget; a flake check runs it, so CI catches a regression.
- **Configurable, declaratively (you; the shell rule):** every behaviour and look a config key with a sensible default (`mail.toml` / `[mail]`, Nix options): views, keys, notifications, accounts' colours and identities, signatures, spellcheck languages, the HTML look (M9). Accounts and secrets in state and the keyring (M4). No settings dialogs beyond the Accounts page; what the window lets you change at runtime is a few toggles (sidebar, a view's sort), kept in state.
- **Settings stick (you):** nothing resets by itself. Spellcheck language per account and identity (config, default the system locale), the language you switch to in a draft kept for that draft and, if you say so, for that recipient; remembered in state and never reset by an update or a restart. A test per remembered setting that a restart keeps it (inferred).
- **Calm (inferred):** few elements (M8: MW1 with a collapsible sidebar), actions on keys, inline confirms with Undo instead of "are you sure", no popups.
- **Keyboard-first (shell 003, inferred keys):** j/k, Enter, e archive, # delete, r/a/f reply/all/forward, c compose, / search, g i inbox, l label, m move, u unread, s star, b sidebar; Ctrl K a command palette; every key in a help sheet (`?`); keys rebindable in config.
- **Spectra's look:** Look scale and Theme roles only, the shared theme, Caelestia's spacing and motion; HTML mail themed too (M9).

**Flaws:** "small" and "HTML as close to the original as possible" (M9) pull apart: a full web engine is not small. Rebindable keys and per-recipient spellcheck add state to keep in step.
**Open:** nothing for now.
