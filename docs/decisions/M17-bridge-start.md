# M17 A refused Bridge login is tried again before the sign-in banner
Status: accepted · Source: you (2026-12-23: the proton account asked to sign in again after a reboot; "an auth failure on a Bridge account … is treated as transient: retry with backoff for a bounded time before showing the sign-in banner … a real wrong password must still end in the banner") + inferred (the cause, the numbers).

**Cause (inferred, from Bridge's log of 2026-12-23):** Bridge opens its IMAP port before it has loaded its users (port 11:54:21.900, the user's IMAP side 11:54:23.050). Mail, started in the same second, logged in at 22.285 and got `NO no such user`, which IMAP can't tell from a wrong password; the worker showed the sign-in banner and tried again only after 300 s (it then worked). systemd's `After=` can't help: Bridge's unit is `Type=simple` and says nothing when its users are loaded.

**Decision (inferred):** a provider says whether its server may refuse a good password for a while (`Provider::refusal_may_pass`; Proton: yes, IMAP: no). For such an account a refused login is tried again (1 s, doubling to 15 s) for `SETTLE` = 2 min from the first refusal in a row, the account showing Connecting; still refused then, it asks to sign in as before. A good login clears the clock, so a Bridge restarted later gets the same grace.

**Flaws:** a really wrong Bridge password shows its banner 2 min late. The grace is a constant, not a config key. The refusal's text (`no such user`) is not read: IMAP gives no code for it, and the time alone covers it.
**Open:** a config key if 2 min is ever wrong; the same grace for a local IMAP server (Dovecot behind a slow keyring)?
