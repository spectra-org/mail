# M11 Mail without Spectra: for friends on any desktop
Status: proposed · Source: you (2026-12-22: "i just want a fast native client that i can share with friends too that use or dont use spectra"); the gaps inferred from an audit of the build.

**Decision (inferred, to pick):**
1. **What already works without Spectra** (README, "Without Spectra"): any Wayland desktop and X11 (Quickshell's FloatingWindow; app-drawn controls where the compositor draws no title bar), the theme from the desktop (light or dark and the accent through the portal) else the built-in Macchiato, notifications through any freedesktop server, links and attachments through xdg-open (shipped, the session's own first), passwords in any Secret Service (GNOME Keyring, KWallet, KeePassXC) or a `password_file`, the flake's `packages.default` and its home-manager module (no shell needed).
2. **A NixOS module** `nixosModules.default` (the package and a user unit for every user) for friends without home-manager. Cheap; one file.
3. **The desktop's own file chooser**: the service asks the portal's FileChooser (D-Bus) and the window falls back to Qt's own dialog without a portal. Today the window always draws Qt's own (the native GTK one aborts without GSettings schemas).
4. **Outside Nix:** a Flatpak (Quickshell and the service in one sandbox; the portal for files and links) as the one package for other distros; AppImage and distro packages not planned.

**Flaws:** the Flatpak sandbox needs `--talk-name=org.freedesktop.secrets` and the network; Quickshell has no Flatpak runtime of its own yet, so the bundle carries Qt (large). The portal chooser adds a D-Bus round trip and a second code path.
**Open:** whether Quickshell runs inside a Flatpak at all (untested); whether the window's theme follows KDE's colour scheme beyond light/dark and accent; GNOME without the AppIndicator extension needs nothing (Mail has no tray).
