# M5 Storage, sync and search
Status: accepted · Source: inferred (all; nothing said yet).

**Decision:**
- **Local cache in SQLite** (`<state>/mail/<account>.db` or one db; WAL): envelopes, flags, labels, threads, sync state; bodies as raw RFC 5322 blobs fetched on open and kept (a size cap, older bodies dropped and fetched again). Offline reading and a fast unified view without the network. Maildir/notmuch: not needed (no other tool reads our cache).
- **Sync** per account in its own task: IMAP IDLE on Inbox (one connection), the other mailboxes polled (every few minutes, on open, after a change); CONDSTORE/QRESYNC when the server has them, else UID ranges and a flag sweep. Gmail: `X-GM-LABELS`/`X-GM-THRID` and only All Mail synced. JMAP: its push and `changes`. Local changes (read, flag, move, label, delete) apply at once and go to an **outbox of operations** that retries; sends go through the outbox too (undo send for a few seconds).
- **Search:** SQLite FTS5 over from/to/subject/body text (bodies we have), plus the server's search for what isn't cached (IMAP SEARCH, JMAP). A small query language (`from:`, `to:`, `is:unread`, `has:attachment`, `in:`, `label:`, `account:`, dates). tantivy only if FTS5 falls short.
- The service owns the data; the window asks it over the socket (list pages, a thread, a body), never opens the db itself.

**Flaws:** a second cache for Proton (Bridge has one): disk twice. Full bodies offline are not default (only opened ones); search then misses bodies never opened, unless "download all" is set. Bodies in the db hold private text on disk: same as Thunderbird, but say it; the state dir is the user's.
**Open:** download all bodies per account (search everything) or on open only? Proposed: headers always, bodies for the last 90 days, a setting.
