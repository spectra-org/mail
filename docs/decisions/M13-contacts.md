# M13 Contacts in compose: completion and groups from the Contacts app
Status: accepted (you, 2026-12-22: "CA1, CW1, CG3. bcc yes default but i can set it to do it different if i want? preferred address"; built on branch `contacts`) · Source: you (contacts C1: "i need contacts cardav (in my case nextcloud) supported so i can use those in mail … so i can send mail to a group from my cardav nextcloud thing") + inferred (everything below not quoted)

**Decision:**
- **Mail asks the Contacts app over its socket** (contacts C1, protocol version 1), through a port (`ports/directory.rs`) and one adapter (`adapters/contacts`): `complete`, `expand`, `used`. No crate of Contacts: apps share sockets, not crates (shell 117/145); Mail keeps its own few wire shapes (`spectra_mail_core::recipients`). A version other than 1 is not asked.
- **Started on demand:** when nobody answers and `spectra-contacts` is installed (its unit, else PATH or `SPECTRA_CONTACTS`), Mail starts it once per run and waits up to 3 s; without it Mail completes from the addresses seen in mail as before.
- **Completion:** Contacts' groups, then its people (ranked by `used`), then the addresses seen in mail that Contacts did not offer (`complete`, `completions` on Mail's socket; `contacts` stays for older clients).
- **A group is one chip (CG3, you):** "Family · 3 of 5", where it goes (Bcc/To/Cc), unfolded on a click: its members (a click drops one for this mail, another click takes them back), the members without an address named, Send as To / Send as Bcc. **To Bcc by default (you):** `[compose] group_bcc = true`; false keeps it in the field it was typed in.
- **At Send** Mail asks `expand` again (the group as it is now) and sends to its members less the dropped ones, each once and not twice with an address already in the mail; when Contacts does not answer, to the members it had when picked. Bcc members are envelope recipients only, never in the headers. Then Contacts hears whom it went to (`used`). A saved draft holds the group's members as plain addresses (the members as picked).
- **`spectra-mail compose --to <address>… --group <id>`:** the compose window filled in (Contacts' Write).

**Flaws:**
- Right after Mail starts Contacts with an empty store, the first completion is empty until Contacts' first sync (a second or two).
- A draft continued later shows the group's members as addresses, not as the group.
- One connection per question (no subscription): fine for typing, a little slower than a held link.

**Open:**
- "Turn into people" and "Open in Contacts" from the mockup's chip menu are not built (the chip's own buttons cover fold, remove and Bcc).
- Shift Enter to add a group as Bcc (C1) is not built; the default already sends groups as Bcc.
