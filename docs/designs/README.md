# Designs

Mail's mockups. `mockups/*.dc.html` are static HTML at real scale (open one in any browser; fonts load from Google Fonts), `mockups/canvas.json` their index (boards, order, pages), as in [the shell's `docs/designs`](https://github.com/spectra-org/shell/tree/master/docs/designs). Catppuccin Macchiato, sizes from the kit's `Look.qml` only; every name, address and mail in them is made up. Accounts in all boards: Personal (Proton, mauve), Work (IMAP, teal), Gmail (peach).

| Page | Boards | What | Decision |
| --- | --- | --- | --- |
| Mail | MailWindow | The main window (1280 × 800), unified inbox of three accounts: MW1 three panes, sidebar + list + conversation, account as a named chip (recommended), MW2 icon rail + list + conversation, account as a colour stripe, MW3 list first, one line per mail, account as a dot, the message full-window on Enter; not picked yet | M1, M6, M7 |
| Mail | MailSidebar | Unified views and each account's folders and labels (248 × 800): MA1 one tree, unified views on top, accounts fold below (recommended), MA2 a switcher on top (All or one account); not picked yet | M6 |
| Mail | MailReading | A conversation (760 × 800): MR1 threaded, read mails folded (recommended), MR2 one mail at a time with a thread strip; plus the rule for HTML mail (remote content blocked, sanitised, links show their domain); not picked yet | M6, M7 |
| Mail | MailCompose | MC1 inline reply under the conversation (recommended for replies), MC2 a compose window (recommended for new mail); the from picker lists every identity of every account; not picked yet | M4, M7 |
| Mail | MailShell | The shell's side: MS1 a bar badge with the unread count and a popout of unread mail, plus notifications (recommended), MS2 notifications only; senders and subjects hidden while sharing; not picked yet | M1, M7 |
| Mail | MailAddAccount | One generic add flow (address, autodetect, only what is missing), Proton one provider of several: PA1 Proton through Bridge you run (recommended now), PA1b Mail drives Bridge's own login (spike first), PA2 Proton's API directly (researching); G Gmail OAuth2 and I any IMAP/SMTP as the same step for other providers; not picked yet | M2, M3, M4 |
