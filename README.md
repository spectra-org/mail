# Spectra Mail

Mail for Linux with many accounts and one unified inbox, Proton Mail included. Experimental.

## Features

- IMAP/SMTP accounts and Proton Mail through Proton Mail Bridge, each with its own folders and labels.
- A local cache with full-text search, so the window is fast and works offline.
- Keyboard first: `j` `k` to move, `e` archive, `r` reply, `c` compose, `/` search.
- HTML mail cleaned by the service, remote pictures off until you allow a sender.
- Drafts saved as you type, undo for moves and deletes, spellcheck.
- Addresses and groups from [Spectra Contacts](https://github.com/spectra-org/contacts).

Works on any Wayland or X11 desktop, with or without the [Spectra shell](https://github.com/spectra-org/shell).

## Install

```nix
# flake.nix
inputs.spectra-mail.url = "github:spectra-org/mail";

# home-manager
imports = [ inputs.spectra-mail.homeManagerModules.default ];
programs.spectra.mail.enable = true;
programs.spectra.mail.proton.runBridge = true;   # optional: Proton Mail Bridge as a user service
```

To try it without installing: `nix run github:spectra-org/mail -- app open`.

## Usage

```sh
spectra-mail app open              # the window
spectra-mail add you@example.org   # or Accounts › Add account in the window
spectra-mail search from:ana is:unread
```

Passwords go to the keyring. Gmail and Outlook sign-in (OAuth2) is not there yet.

## Configuration

Settings go in `programs.spectra.mail.settings` or `~/.config/spectra/mail.toml`. Every key, Proton setup and how it works: [`docs/how-it-works.md`](docs/how-it-works.md). For contributors: [`docs/details.md`](docs/details.md).

## Development

```sh
nix develop -c cargo test --workspace
nix develop -c tools/gallery/render.sh <outdir> all   # the window off-screen
nix flake check
```

## License

GPL-3.0-only. Shared code comes from the [kit](https://github.com/spectra-org/kit).
