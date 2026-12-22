# M2 Providers: a mail domain with ports, one adapter per provider
Status: proposed (v1 adapters picked, you) · Source: you (2026-12-22: "Proton isn't the only thing it should be able to do; just like Outlook or Thunderbird it must be able to use SMTP, IMAP, etc. And as always we do this all with domain-driven design, so supporting one and adding support for others is easy") + inferred (the ports, the layout, the order).

**Decision:** the service is a provider-neutral **mail domain** with **ports** (traits); every provider is an **adapter** behind them. The domain never names a provider.

```
crates/mail-service/src/
  domain/            # no I/O, no provider names
    account/         # Account, Identity (from-addresses, aliases), AccountId
    mailbox/         # Mailbox (role: inbox/sent/drafts/trash/spam/archive/all/custom), Label, LabelKind (folder|tag)
    message/         # Envelope, Flags, MessageRef {account, provider id}, Body parts, Attachment
    thread/          # threading (References/In-Reply-To, provider thread ids win)
    draft/           # Draft, Outbox entry, send state
    sync/            # SyncState per mailbox (uidvalidity, modseq, cursor), Change (added/flags/labels/removed)
    view/            # View = query over all accounts (unified inbox, unread, flagged, per-account)
    search/          # Query language and its parse
  ports/             # traits only
    remote.rs        # RemoteMail: list_mailboxes, fetch_changes(since: SyncState) -> Changes, fetch_body, set_flags, set_labels, move_to, delete, append_draft
    push.rs          # Push: watch(mailboxes) -> stream of "something changed" (IDLE, JMAP push, Bridge)
    send.rs          # Sender: send(raw message, envelope) -> sent id
    auth.rs          # Auth: the account's sign-in (password, app password, OAuth2, bridge) via the kit's LoginFlow
    discover.rs      # Discover: address -> candidate settings (autoconfig, SRV, known providers)
    store.rs         # MailStore: the local cache (M5)
    index.rs         # SearchIndex (M5)
  adapters/
    mod.rs           # the one list: registers each provider (kind name -> constructors)
    imap/            # RemoteMail + Push over IMAP (async-imap); quirks per server in imap/quirks/
    smtp/            # Sender over SMTP (lettre)
    proton/          # Proton: bridge/ (IMAP+SMTP via the imap and smtp adapters, Bridge's cert and lifecycle) (M3)
    jmap/            # RemoteMail + Push + Sender over JMAP
    gmail/           # IMAP/SMTP with OAuth2 + X-GM labels and thread ids; the REST API later
    outlook/         # IMAP/SMTP with OAuth2; Graph later
    sqlite/          # MailStore + SearchIndex (M5)
    discover/        # autoconfig, SRV, the known-provider table
  service/ run/ cli/ # wiring, the socket, the CLI
```

**An adapter implements:** `RemoteMail` (required), `Sender` (required, or names another adapter: IMAP pairs with SMTP), `Push` (optional; without it the domain polls), `Auth` (its sign-in steps), plus a `Capabilities` value (labels or folders, server threads, server search, CONDSTORE) the domain reads instead of asking "which provider". **Adding a provider = one folder under `adapters/` + one line in `adapters/mod.rs`; no domain change.** Labels vs folders are mapped in the domain (M6), so unified views work across providers.

**Order (you, 2026-12-22: "currently I only need those 2 (IMAP/SMTP + Proton via Bridge) but next we can add Gmail and Outlook if they need their own stupid thing"):** v1 builds only **`imap/` + `smtp/`** (generic, any server, also what Bridge speaks) and **`proton/`** (Bridge: config, cert, lifecycle on top of them). **Next:** `gmail/` and `outlook/` (IMAP/SMTP with OAuth2, or their own APIs if they need them). **Later (parked):** `jmap/`. Proton's API directly only if M3's spike says so. The ports are still designed for all of them, so the later ones need no domain change.

**Flaws:** a neutral domain costs a little: Gmail's and Proton's labels and server threads have to fit one model (M6); provider extras (Proton's expiring mail, Gmail categories) need a capability or stay out. Testing needs a fake per port (fake IMAP server, fake SMTP, fake JMAP).
**Open:** async-imap or imap-next/imap-codec for the IMAP adapter (research.md; proposed: async-imap, the most production use). Does a provider REST API (Gmail, Graph) ever earn its adapter, or is IMAP+OAuth2 enough?
