# M22 Recipients as contacts: chips in To, Cc and Bcc
Status: proposed · Source: you (2026-12-23: recipients in To/Cc/Bcc should "look like contacts, photo etc., Outlook-style") + inferred (everything below; mockup `MailRecipientChips`, not picked yet).

**Proposal (inferred), RC1 recommended:**
1. **A recipient is a chip:** the contact's avatar (photo or initials, the same `Avatar` as the completion popup, M19) and its name. RC1 name only, the address a tooltip; RC2 the address in caption type under the name (44 px chip); RC3 28 px, name only, the focused chip (hover, selection, caret beside it) grows by its address and the x.
2. **Kinds:** a known contact (photo or initials); a stranger (valid address, no contact): the address, a dashed outline, an "Add to contacts" in its tooltip (RC1), caption (RC2) or grown chip (RC3), the same action as M19's card; a group: the existing GroupChip, unchanged; an invalid address: red outline and an error mark, Send is blocked until it is fixed or removed.
3. **Typing:** the caret sits after the last chip on the same line; a comma, semicolon, Enter, Tab (with no completion open) or leaving the field closes a chip; a taken completion becomes a chip at once; double-click turns a chip back into text.
4. **Keyboard:** Backspace on an empty caret selects the last chip (ring), a second Backspace or Delete removes it; Left/Right move the selection (Right past the last returns to the caret); Enter opens the contact card (M19); Esc returns to typing.
5. **Overflow:** wrapped, the field grows to four lines then scrolls inside itself; unfocused, a long list folds to the first chips and "+N more", focusing the field unfolds it.
6. **Sharing:** no photos, names or addresses (grey discs and bars, the group keeps its icon), as the list does; a chip's tooltip and card stay closed.
7. **Without Contacts (M11):** the same chips with initials from the header name or the address, no stranger hint, no card.

**Stored:** the draft stays the plain text of the field (`Name <addr>, …`), as M18 needs (Bridge takes only addresses in To/Cc/Bcc); the chips are made from that text when a draft opens and from every edit; nothing new reaches the service or the draft's file.

**Flaws:** the field's shape changes from a pill to a rounded rectangle, so the compose window's fields look different from the Subject field; every chip needs a contact lookup (one `lookup` per address, cached for the open window, Contacts slow or absent: initials until it answers, so chips change after opening); a display name with a comma needs quoting in the stored text; RC2 is wide and folds to +N early; RC3 reflows the line while the caret moves along it; photos at 24 px are small.

**Open:** a pasted list of addresses (one chip each, also `Name <addr>; …` from Outlook); dragging a chip between To, Cc and Bcc (parked? it is the Outlook habit); whether Cc and Bcc show when empty as today; the avatar's colour for a stranger (neutral grey now); whether an invalid chip may stay in a saved draft (M18 says Bridge refuses it: the draft would keep it as text outside To/Cc/Bcc); whether one chip's x or a right-click menu carries "Move to Cc/Bcc" (declarative: probably a key only).
