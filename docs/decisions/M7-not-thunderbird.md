# M7 "Not Thunderbird": the principles
Status: proposed · Source: you (2026-12-22: "a little like Thunderbird but I really hate Thunderbird") + inferred (what you hate and the principles; please correct).

**What you likely hate (inferred):** a cluttered window (toolbars, tabs, menus, spaces bar, many panes at once); a dated look that ignores the desktop's theme; slow start and indexing, beach-balling on big folders; popups and modal dialogs (account wizard, "are you sure", update nags, the add-on manager); profiles and prefs.js, settings spread over many dialogs; a click-heavy account setup; folder trees per account with no good unified view.

**Principles:**
- **Calm:** one window, few elements; the list and the message, the sidebar foldable; no toolbars, actions on keys, hover and a small row of buttons; no popups (inline confirms with Undo instead of "are you sure").
- **Keyboard-first** (shell 003): j/k, Enter, e archive, # delete, r/a/f reply/all/forward, c compose, / search, g i (go inbox), l label, m move, u unread, s star; a command palette (Ctrl K); every key shown in a help sheet.
- **Fast:** opens on the local cache (M5), lists virtualised, sync in the background, never blocks the window.
- **Spectra's look:** Look scale and Theme roles only, the shared theme, Caelestia's spacing and motion.
- **Declarative** (shell rule): accounts' looks and behaviour, views, keys, notifications in config/Nix; accounts and secrets in state/keyring (M4); no settings dialogs beyond the Accounts page.
- **Plain text first, safe HTML:** remote content blocked by default (per sender "load images"), HTML sanitised; a formatted view in a sandboxed renderer only on request.
- **No add-ons, no calendar, no chat, no RSS** in this app (calendar is its own app).

**Flaws:** "no popups" means compose needs a place (inline or its own window, MC1/MC2). Plain-text-first upsets newsletters and HTML-only mail.
**Open:** your list of what you hate (question 5); HTML rendering (question 4).
