# Spectra Mail: details

For contributors: where the code is and how to check it. Decisions M1–M9 in `docs/decisions/`.

- `crates/mail-core` (`spectra-mail-core`): the config (`mail.toml`, `[mail]`), the model and the protocol, paths and how to start the service. No runtime.
- `crates/mail-service` (`spectra-mail`): `domain/` (accounts, mailboxes and labels, messages, threads, drafts and the outbox's ops, sync plans, views, the search query), `ports/` (RemoteMail, Push, Sender, Provider, Lookup, Pictures, Notifier, Chooser, MailStore, SearchIndex), `adapters/` (`sqlite` the cache and FTS5 index, `net` TCP/TLS with a pinned certificate, `imap`, `smtp`, `proton` with Bridge, `discover`, `notify`, `portal` the file chooser over the kit's `spectra-portal`, `pictures` an allowed mail's remote pictures over HTTPS), `content/` (HTML to text, sanitising, the CSS inliner, the painter for the HTML view, remote pictures inlined, contrast), `service/` (the hub, clients, requests, accounts, workers, outbox, notifications, prefs) and `cli/`.
- `crates/spell` (`spectra-spell`): spellchecking with Hunspell dictionaries (spellbook), the personal word list, the words of a text in UTF-16 ranges; no Mail type in it (kit-ready). Dictionaries from `SPECTRA_MAIL_DICTS`, then `hunspell/` and `myspell/` in the XDG data dirs.
- `crates/mail-fake` (`spectra-mail-fake`, not published): a fake IMAP (IDLE, CONDSTORE, MOVE, literals) and SMTP server with made-up mail, TLS or STARTTLS with a self-signed certificate, a Bridge layout; the tests run it in-process, live checks and the budget probe as a binary on 127.0.0.1.
- `shell/`: the Mail window, its own Quickshell process (`mail-app.qml`): `modules/mail/` the data (MailLink: the socket as role `app`; Mail: views, list, conversation, actions; MailApp: open, close, IPC `mailapp`), `designs/minimal/mail/` the looks. The kit's QML through `links.txt` (`tools/kit-link`).
- `plugin/` (M15): `Spectra.Mail.Html`, a C++ QML module (CMake, Qt 6, litehtml from nixpkgs; `nix/html.nix`, `packages.spectra-mail-html`): `HtmlView` lays out and draws a mail's HTML with litehtml on QPainter (`container`: fonts, text, backgrounds, borders, pictures from `data:` URLs only, list markers; `selection`: the text runs, hit tests, copy; `report.cpp`: the layout in numbers for the probe). The package puts it on qs's `QML_IMPORT_PATH`; the dev shell sets `QML_IMPORT_PATH` and `SPECTRA_MAIL_HTML_QML` to its build (re-enter it after a change in `plugin/`). No network, no disk, no scripts.
- `tools/gallery/render.sh <outdir> [style|all] [Pages]`: the window off-screen with made-up data (compare with `docs/designs/mockups`); with `GALLERY_ENTRY=html-probe.qml` the HTML probe (every demo HTML mail in HtmlView at a wide and a narrow pane: no text squeezed into a column under 200 px, nothing past the right edge; the flake check `html-probe`). `tools/budget-probe/run.sh`: M7's budget (also the flake check `budget-probe`).

## Checks
```
nix develop -c cargo test --workspace     # the adapters and the service against the fake servers, FakeStore
nix develop -c tools/gallery/render.sh /tmp/claude-$UID/mail-gallery filled
nix develop -c tools/sandbox -- tools/budget-probe/run.sh   # with spectra-mail and spectra-mail-fake on PATH (or SPECTRA_MAIL, SPECTRA_MAIL_FAKE)
nix build .#checks.x86_64-linux.budget-probe
```

## Live check (never a real server)
Inside `tools/sandbox` (from the dev shell, so qs and Xvfb are on PATH): two fakes (`spectra-mail-fake --security tls --demo "Sam Carter" --trickle 30 --cert-out $TMPDIR/w.pem`, and `--bridge --security starttls --imap 1143 --smtp 1025 --cert-out $TMPDIR/b.pem`), a `SPECTRA_MAIL_CONFIG` declaring both with `password_file`s (`tls_cert` the first's pem, `[proton] cert` the second's), `spectra-mail serve`, then the window (`qs -p shell/mail-app.qml` on a private Xvfb, or `--wayland` for a window you can see). `tools/budget-probe/run.sh` is the same setup written down. `--demo NAME` gives a fake the demo set (conversations over Inbox and Sent, drafts, HTML mail, files, folders); `--seed N` adds N generated mails.
