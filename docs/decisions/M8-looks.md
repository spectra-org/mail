# M8 The looks: MW1 with a collapsible sidebar, MA1, MR1, MC1 for replies, MS2
Status: proposed (picks made, not built) · Source: you (2026-12-22: "MW1 and if its too wasteful maybe have left one collapsible to MW2 kinda thing?, MA1 MR1, MC1 but only like that when doing reply and not when writing new mail. Shell no bar badge! MS2, PA1 with bridge") + inferred (the details marked). Boards: `../designs/mockups/Mail*.dc.html`.

**Picked (the defaults):**
- **MW1** three panes: sidebar, list, conversation; the account as a named chip in unified lists.
- **The sidebar collapses to MW2's rail (you):** 248 px tree ⇄ 64 px rail (Compose, the unified views as icons with unread dots, a disc per account in its colour; hover names them, a click opens that account's inbox). Toggle: `b` or the button at the sidebar's top (inferred); the window remembers it (state, not config); `[mail.window] sidebar = "open"|"rail"` sets the start (inferred). Below ~1100 px wide it starts as the rail (inferred).
- **MA1** one tree: unified views on top, accounts below, each folds.
- **MR1** threaded conversation, read mails folded, the newest open.
- **MC1 for replies and forwards only (you):** inline under the conversation (`r`, `a`, `f`). **New mail opens MC2's compose window** (`c`; its own Hyprland window). The from picker in both.
- **MS2** notifications only, no bar entry (M1).
- **PA1** Proton through Bridge (M3).

Not taken (kept in the boards only): MW2 as its own layout (its rail lives on as the collapsed sidebar), MW3, MA2, MR2, MS1.

**Flaws:** the rail hides folder and label names (hover, or `g` for the folder picker). A reply being written inline is lost from view when you move to another mail: it stays a draft and the conversation shows "Draft" (inferred).
**Open:** whether a reply can be popped out to a window (`Shift R`, proposed yes).
