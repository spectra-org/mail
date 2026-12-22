# M6 The mailbox model: labels in the core, unified and per-account views
Status: accepted · Source: you (2026-12-22: "unified and separated inboxes") + inferred (the model).

**Decision:**
- **One model for all providers:** a message (per account) carries a set of **labels**; a label has a kind (`folder`: a message is in exactly one of them; `tag`: any number) and an optional **role** (inbox, sent, drafts, trash, spam, archive, all, starred). IMAP folders map to folder labels (roles from SPECIAL-USE or names), Gmail labels and Proton labels to tags (Proton's `Folders/` to folders, `Labels/` to tags, Starred to the flagged flag), JMAP mailboxes by their role. Moving = changing the folder label; labelling = adding a tag. The adapter maps; the domain never asks which provider.
- **Views** are queries over every account: **Unified inbox** (role inbox, all accounts; the default), Unread, Flagged, Drafts, Sent (unified), and per account its own tree (folders, then labels). Your own **smart views** in config (`[[mail.views]] name, query`, the M5 query language), e.g. "Work today: account:work is:unread".
- **Threads** per account (provider thread ids when given, else References); never merged across accounts. A thread shows in a view if any of its messages match.
- In unified lists each row shows its **account chip** (colour + short name); replying uses the account (and identity) the mail came to.

**Flaws:** Gmail's model (a message in many labels, "archive" = drop Inbox) and IMAP's (one folder) feel different under one UI; "Move to" for a Gmail message removes the Inbox label only. Duplicates when the same mail reaches two accounts (forwarding) are shown twice.
**Open:** collapse duplicates by Message-ID across accounts? Which views show by default in the sidebar (proposed: Inbox, Unread, Flagged, Drafts, Sent, then accounts)?
