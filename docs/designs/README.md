# Designs

Mail's mockups. `mockups/*.dc.html` are static HTML at real scale (open one in any browser; fonts load from Google Fonts), `mockups/canvas.json` their index (boards, order, pages), as in [the shell's `docs/designs`](https://github.com/spectra-org/shell/tree/master/docs/designs). Catppuccin Macchiato (Latte for the light theme), sizes from the kit's `Look.qml` only; every name, address and mail in them is made up. Accounts in all boards: Personal (Proton, mauve), Work (IMAP, teal), Gmail (peach).

| Page | Boards | What | Decision |
| --- | --- | --- | --- |
| Mail | MailWindow | The main window (1280 × 800), unified inbox of three accounts: **picked (you, 2026-12-22): MW1** three panes, sidebar + list + conversation, account as a named chip, **the sidebar collapsible to MW2's rail** (`b` or the button beside Compose; both states drawn); not taken: MW2 as its own layout (colour stripes), MW3 list first | M8 |
| Mail | MailSidebar | Unified views and each account's folders and labels (248 × 800): **picked: MA1** one tree, unified views on top, accounts fold below, folds to the 64 px rail; not taken: MA2 a switcher on top | M6, M8 |
| Mail | MailReading | A conversation (760 × 800): **picked: MR1** threaded, read mails folded; not taken: MR2 one mail at a time; the rule for remote content | M6, M8 |
| Mail | MailCompose | **Picked: MC1** inline, for replies and forwards only, and **MC2** a compose window for every new mail; the from picker lists every identity of every account | M4, M8 |
| Mail | MailShell | The shell's side: **picked: MS2** notifications only (no bar entry; the shell's privacy mode holds them while sharing); not taken: MS1 bar badge + popout | M1, M8 |
| Mail | MailAddAccount | One generic add flow (address, autodetect, only what is missing), Proton one provider of several: **picked: PA1** Proton through Bridge, a Bridge you run or (optional, off by default) one Mail runs, its first sign-in through a terminal; PA1b the sign-in on Mail's page (after a spike), PA2 Proton's API directly (researching); G Gmail OAuth2 and I any IMAP/SMTP as the same step for other providers | M2, M3, M4 |
| Mail | MailHtml | HTML mail as close to the original as possible, themed like the shell (you, 2026-12-22): one newsletter HO original (the toggle, `O`), **HD adapted to the dark theme** (default in dark: partial inversion, brand colours and pictures kept, logo plate), **HL the light theme**; renderer: litehtml in v1 (M9; the board still says "open", it predates that) | M9 |
