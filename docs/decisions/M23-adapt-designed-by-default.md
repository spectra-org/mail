# M23 Designed HTML mail is adapted to the theme by default
Status: accepted · Source: you (2026-12-23: "id like the mail to have the adapt to theme in html on by default") + inferred (the config key, the memory). Changes M14's HR1a default (designed mail on its paper); HR1c, the 4.5:1 rule and the card stay.

**Decision (inferred):**
- `[mail.html] designed = "adapted" | "card"`, default `adapted`: a mail with backgrounds of its own is recoloured to the theme (M14 HR1c) like a plain one; `card` is the old behaviour (as designed, on its paper). `look = "original"` still shows every mail as sent, designed ones too.
- `O` on a designed mail switches to the other look and **remembers it per sender, either way**: `prefs.json` keeps `adapted` (as before) and a new `card` set (same file, same per-sender key). The choice a sender has beats the config default.
- **Migration:** nothing is rewritten. A sender in `adapted` (chosen under the old default, where adapting was the opt-in) stays adapted under either config value, so it does not flip. A sender never chosen follows the config, so under the new default a designed mail you had only ever seen as a card is now adapted: that is the change you asked for, and `O` brings the card back (remembered). Senders who were on the card by default cannot be told from the ones who were never opened, so they are not carried over as `card`.

**Flaws:** a brand-coloured design can flatten adapted (M14's Flaws: a band turns darker than the brand, light-on-light detail); a sender who was happy on the card must press `O` once; the `card` set grows with every sender kept as designed.
**Open:** none.
