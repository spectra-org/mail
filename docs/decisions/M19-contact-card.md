# M19 Senders as contacts: names and photos from Contacts, a contact card, Add to contacts
Status: accepted (you, 2026-12-23: "CR1 CC1 CA1") · Source: you (2026-12-23: "mail should have stronger contact integration. like save mail to a contact, just show the contact if the mail is of one of my contacts, including the photo and clicking reveals what mail it came from. just basic stuff that outlook does. maybe we can have a button that opens contacts app.") + inferred (everything below not quoted). Mockup: `../designs/mockups/MailContacts.dc.html`.

**Decision (inferred):**
- **Known senders and recipients:** an address that belongs to a contact in Contacts (contacts C1) shows the contact's display name and photo (C2's thumbnail) instead of the header's name and the initials: in the list row's avatar and name (**CR1** photo avatar plus the contact's name, recommended; CR2 the header name kept, a small contact mark beside it), in the conversation's message headers, and in the To/Cc line. A contact without a photo keeps its initials, drawn from the contact's name. The header name stays in the card ("Sent as: …"), never lost.
- **A click on a sender or recipient opens a contact card (CC1, a popover from the name, recommended; CC2 a side panel, CC3 inline under the header):** photo, name, company; every address of the contact with **the one this mail came from (or went to) marked** ("this mail"); actions **Write** (the compose window to that address), **Copy address**, **Search mail from this person** (`from:` each of the contact's addresses, in the list's search field), **Open in Contacts** (the Contacts window on that contact). Keys: `Enter` on a focused name opens it, `Esc` closes it.
- **Unknown senders:** the same card with the header's name and the address, Write, Copy address, Search, and **Add to contacts** (a new contact from the name and the address) and **Add to existing contact** (a search field over Contacts' people, `complete`; the pick gets this address as one more). Add: **CA1** one press, the contact made in the default address book, an Undo toast for 8 s (recommended), or **CA2** a small form first (first name, last name, the address, the book picker). The header name is split on the last space ("Maya Lindqvist" → Maya / Lindqvist; "Lindqvist, Maya" on the comma), a name that is the address or empty leaves the names empty (inferred).
- **Mail without Contacts works as now (M11):** Contacts not installed → no lookups, initials and header names, the card with Write, Copy address and Search only (no Add, no Open in Contacts). Installed but not answering → started once per run as for completion (M13); until it answers, the same fallback. A Contacts too old for these messages (no `lookup` in its hello's `features`) → the same fallback.
- **While sharing:** Mail already hides senders and subjects; photos are not drawn either (initials only), as in Contacts' own window (C2). The card does not open while sharing.

**Protocol (contacts-core, stays version 1: every addition is new, optional, and announced):**
- **`Hello` gains `features`** (a list, empty when absent): `["lookup", "add_address", "default_book"]`. Mail asks only for what is listed, so an older Contacts is simply "no card actions", never an error. No version bump: M13's Mail refuses any version but 1, and a bump would break the Mail already released.
- **`lookup {req, addresses}`** (at most 200, case folded) → **`found {req, items: [{address, id, name, company, photo, book, writable}]}`**, only the matched ones (a missing address is "not a contact"). `photo` is the thumbnail's path (C2), empty when none; `writable` says whether Add to existing can write that contact's book. One address in two contacts: the one with that address preferred, else the first by name (inferred).
- **The card's details** use the existing `get {id}` (every address, company, photo); nothing new.
- **`add_address {req, id, address}`** → `saved`: adds the address as one more `EMAIL` to the contact, written through CardDAV like any edit (ETag, 412 → `conflict`, a read-only book → `read_only`). An address the contact already has is `ok` with nothing written.
- **Create** is the existing `save {id: none, contact}`; with no `book`, Contacts puts it in its **default book**: new `default_book` in Contacts' config (a book name or id, like `hide_books`), else the first writable book of the first account. CA2's picker lists the writable books from Contacts' `state`.
- **Open in Contacts is a command, not a socket message:** `spectra-contacts app --contact <id>` (the qsapp IPC target `contactsapp` gets a `show(id)`; the window starts if it is not running). The service does not own the window; this mirrors Contacts' Write, which runs `spectra-mail compose`.
- **`changed`** (exists) tells Mail to drop its cache; Mail holds one connection to Contacts while its window is open to hear it (for completion it still asks per question).
- **Where it lives in Mail:** the `Directory` port (`ports/directory.rs`) gains `lookup`, `add_address`, `create`, the contacts adapter speaks them; `NoDirectory` answers "none".

**Caching (inferred):** the **service**, not the window, asks: when it builds a list page or a conversation for the window it collects the senders and recipients it has no answer for, asks one batched `lookup`, and puts `contact: {id, name, photo}` (or nothing) into the rows it sends. Answers, also "not a contact", are kept in memory for the run (at most 10 000 addresses, the oldest dropped), cleared on `changed`, on Mail's own add, and when Contacts' process changes (its hello's pid). Scrolling a page already sent asks nothing; a new page asks once for the addresses it adds. The window never talks to Contacts except to run `spectra-contacts app --contact`.

**Privacy:** names, addresses and photos pass between Mail's service, Mail's window and Contacts' service only, over the user's own sockets; **the daemon sees none of it** (Mail's notifications keep the header name, M1: no lookup for a notification, inferred). The photo is a file in Contacts' state dir, read by Mail's window like any local image. Logs: counts only ("lookup 23, 7 known").

**Flaws:**
- The first page after Mail starts Contacts with an empty store shows initials until Contacts' first sync and its `changed` (a second or two), then redraws.
- The contact's name replaces what the sender wrote: a mail from a shared address (a family address in one contact) shows the contact's name for everyone writing from it. The card's "Sent as" keeps the header name.
- The list row's text changes under a mail when a contact is renamed; deliberate, but a list may reorder its look under the pointer once.
- `features` in the hello is a small new idea for one pair of apps; a version bump would be cleaner if Mail and Contacts are always released together (they are not).
- Holding one connection while the window is open is a second way of talking to Contacts beside M13's per-question one.
- CA1's one press can make a contact with a poor name ("noreply", "Amazon.de"); Undo or editing in Contacts fixes it.

**Open (yours):**
- CC1, CC2 or CC3; CR1 or CR2; CA1 or CA2.
- Show contacts' names in notifications too (no: the notification is made before any lookup, recommended) or look them up first?
- "Search mail from this person": all the contact's addresses (recommended) or only this one?
- Later: a contact's recent mails in the card, a "VIP" or "people only" view (`is:contact`), photos for unknown senders (BIMI, Gravatar: never by default, a request with the address).

**As built (inferred, 2026-12-23; overrule any):**
- **Contacts C3** carries the protocol, plus `remove_address` (not above): CA1's Undo of Add to existing takes the address off again without Mail round-tripping a whole card through `save`. Undo of Add to contacts is the existing `delete`.
- **The held connection does the starting:** a list page's `lookup` never starts Contacts and never waits on it (the list stays as fast as without it); the connection Mail holds while a window is open starts it once per run, and its hello (a new pid, or the card newly offered) redraws the list. An older Contacts is connected once and let go, asked again every 15 s.
- **Search from this person:** every address of the contact as `from:` terms; several `from:` now match **any** of them (a mail has one sender; before, all had to match, which only a name's two words could).
- **Rows:** the sender's contact, and in Sent and Drafts the first recipient's (`to_addr`, `to_contact`). A message carries `contacts` (sender, To, Cc by address).
- **State `contacts`:** true while Contacts answers with `lookup` and `add_address`; false: the fallback card (Write, Copy, Search).
- **Add to existing:** the card turns into a search over Contacts' people (`complete`'s contacts); a press adds the address.
