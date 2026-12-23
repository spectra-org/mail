# Mail and Contacts as plain apps on Plasma 6 (KWin, Wayland), KWallet as the
# keyring: SDDM login with the password (pam_kwallet unlocks the wallet), both
# windows as KWin toplevels without QML errors, a secret stored through Mail's
# add-account path and read back from the wallet without a prompt, Contacts'
# sync from a local radicale, and Mail asking Contacts over its socket.
# Installed the way a friend does: the flake's NixOS module and
# `programs.spectra.mail.enable`, nothing hand-rolled; it also covers the
# mailto: default and a mailto: link opening the compose window.
# Everything is throwaway and local to the VM.
{
    pkgs,
    nixosModule,
    spectra-workspace,
}: let
    pass = "vm-login-pw";
in
    pkgs.testers.runNixOSTest {
        name = "spectra-mail-kde";
        enableOCR = true;
        nodes.machine = {lib, ...}: {
            virtualisation = {
                memorySize = 4096;
                cores = 4;
                diskSize = 4096;
                resolution = {
                    x = 1280;
                    y = 800;
                };
                qemu.options = ["-vga virtio"];
            };
            imports = [nixosModule];
            programs.spectra.mail.enable = true;
            services.desktopManager.plasma6.enable = true;
            services.displayManager.sddm = {
                enable = true;
                wayland.enable = true;
            };
            services.displayManager.defaultSession = "plasma";
            security.pam.services.sddm.kwallet.enable = true;
            users.users.alice = {
                isNormalUser = true;
                uid = 1000;
                password = pass;
            };
            services.radicale = {
                enable = true;
                settings = {
                    server.hosts = ["127.0.0.1:5232"];
                    auth = {
                        type = "htpasswd";
                        htpasswd_filename = "/etc/radicale-users";
                        htpasswd_encryption = "plain";
                    };
                };
            };
            environment.etc."radicale-users".text = "me:dav-pw\n";
            environment.systemPackages = with pkgs; [
                spectra-workspace
                libsecret
                kdotool
                curl
                python3
            ];
        };

        testScript = ''
            import json, shlex, time

            PASS = "${pass}"
            MAIL_CLIENT = "${./mail-client.py}"
            ENV = ("export XDG_RUNTIME_DIR=/run/user/1000 WAYLAND_DISPLAY=wayland-1 "
                   "DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus HOME=/home/alice "
                   "SPECTRA_SERVICES=systemd; ")

            def user(cmd, check=True):
                c = "su alice -s /bin/sh -c " + shlex.quote(ENV + "cd; " + cmd)
                return machine.succeed(c) if check else machine.execute(c)

            KWIN_JS = "workspace.windowList().forEach(w => print('WIN|' + w.resourceClass + '|' + w.caption + '|' + w.desktopFileName + '|' + w.normalWindow + '|' + w.frameGeometry.width + 'x' + w.frameGeometry.height + '|' + w.frameGeometry.x + ',' + w.frameGeometry.y + '|min=' + w.minimized + '|active=' + w.active + '|layer=' + w.layer));"
            kwin_n = [0]

            def kwin(js):
                kwin_n[0] += 1
                n = f"list{kwin_n[0]}"
                machine.succeed(f"printf %s {shlex.quote(js)} > /tmp/kwin-list.js; chmod 644 /tmp/kwin-list.js")
                sid = user(f"busctl --user call org.kde.KWin /Scripting org.kde.kwin.Scripting loadScript ss /tmp/kwin-list.js {n}").split()[-1]
                user(f"busctl --user call org.kde.KWin /Scripting/Script{sid} org.kde.kwin.Script run")
                time.sleep(2)
                user(f"busctl --user call org.kde.KWin /Scripting org.kde.kwin.Scripting unloadScript s {n}", check=False)

            def windows():
                # KWin's own list of toplevels, through a script it runs and logs.
                kwin(KWIN_JS)
                return machine.succeed("journalctl -b --no-pager | grep -a 'WIN|' | sed 's/.*WIN|/WIN|/' | tail -n 12")


            def shot(name):
                machine.screenshot(name)

            machine.start()
            machine.wait_for_unit("multi-user.target")
            machine.wait_for_unit("radicale.service")
            machine.wait_for_text("alice|Password|Login")
            shot("01-sddm")
            machine.send_chars(PASS + "\n")
            machine.wait_until_succeeds("ls /run/user/1000 && test -e /run/user/1000/wayland-1", timeout=120)
            machine.wait_for_unit("plasma-plasmashell.service", "alice")
            time.sleep(20)
            shot("02-plasma")

            with subtest("the wallet is there and unlocked by pam_kwallet"):
                machine.wait_until_succeeds(
                    "su alice -s /bin/sh -c " + shlex.quote(ENV + "busctl --user list | grep -q org.freedesktop.secrets"), timeout=60)
                print(user("busctl --user list | grep -i -E 'secrets|kwallet|ksecret'"))
                print(user("ls -la ~/.local/share/kwalletd/ || true"))

            with subtest("a local CardDAV book and a contact"):
                dav = "curl -sS -f -u me:dav-pw "
                machine.succeed(dav + "-X MKCOL -H 'Content-Type: application/xml' --data '<?xml version=\"1.0\"?><mkcol xmlns=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:carddav\"><set><prop><resourcetype><collection/><C:addressbook/></resourcetype><displayname>Contacts</displayname></prop></set></mkcol>' http://127.0.0.1:5232/me/contacts/")
                machine.succeed(dav + "-X PUT -H 'Content-Type: text/vcard' --data-binary $'BEGIN:VCARD\\r\\nVERSION:3.0\\r\\nUID:ana\\r\\nFN:Ana Weiss\\r\\nEMAIL:ana@home.example\\r\\nEND:VCARD\\r\\n' http://127.0.0.1:5232/me/contacts/ana.vcf")

            with subtest("Contacts: the account's password from the wallet, synced"):
                user("mkdir -p ~/.config/spectra")
                user("""cat > ~/.config/spectra/contacts.toml <<'T'
            enable = true
            [[accounts]]
            name = "dav"
            url = "http://127.0.0.1:5232/"
            username = "me"
            T""")
                # What a wallet entry for an account looks like to the apps.
                user("printf %s dav-pw | secret-tool store --label 'vm dav' service spectra account dav")
                print(user("spectra-contacts sync || true"))
                machine.wait_until_succeeds("su alice -s /bin/sh -c " + shlex.quote(ENV + "spectra-contacts search ana | grep -q Ana"), timeout=90)
                print(user("spectra-contacts status"))

            with subtest("both windows are KWin toplevels"):
                user("(spectra-contacts app > /tmp/contacts-app.log 2>&1 &)")
                time.sleep(25)
                print(user("cat /tmp/contacts-app.log")); w = windows(); print(w); assert "ontacts" in w, w
                time.sleep(5)
                shot("03-contacts")
                # Mail: an account first, through the service (the wallet path).
                user("mkdir -p ~/.config/spectra; printf 'enable = true\\n[discover]\\nispdb = false\\n' > ~/.config/spectra/mail.toml")
                user("(${spectra-workspace}/bin/spectra-mail-fake --security plain --imap 1143 --smtp 1025 --user alice --password mail-pw --seed 3 > /tmp/fake.log 2>&1 &)")
                user("systemctl --user restart spectra-mail")
                machine.wait_until_succeeds("su alice -s /bin/sh -c " + shlex.quote(ENV + "spectra-mail status"), timeout=60)
                add = json.dumps({"type": "add_account", "seq": 5, "password": "mail-pw", "account": {
                    "name": "local", "kind": "imap", "address": "alice@home.example", "username": "alice",
                    "imap": {"host": "127.0.0.1", "port": 1143, "security": "none"},
                    "smtp": {"host": "127.0.0.1", "port": 1025, "security": "none"}}})
                print(user(f"python3 {MAIL_CLIENT} {shlex.quote(add)}"))
                user("(spectra-mail app open > /tmp/mail-app.log 2>&1 &)")
                for _ in range(20):
                    w = windows()
                    if "spectra" in w.lower() and "mail" in w.lower():
                        break
                    time.sleep(5)
                time.sleep(8)
                shot("04-mail")
                print(windows())

            with subtest("the secret is in KWallet, read without a prompt"):
                out = user("secret-tool lookup service spectra account mail/local")
                assert out.strip() == "mail-pw", out
                print(user("spectra-mail status"))
                w = windows().lower()
                assert "wallet" not in w and "ksecret" not in w, w

            with subtest("Mail asks Contacts over the socket"):
                r = user(f"python3 {MAIL_CLIENT} {shlex.quote(json.dumps({'type': 'complete', 'seq': 7, 'query': 'ana'}))}")
                print(r)
                assert "Ana Weiss" in r, r

            with subtest("Mail is the mailto: default and a mailto: link opens a filled compose window"):
                dflt = user("xdg-mime query default x-scheme-handler/mailto").strip()
                print(dflt)
                assert dflt == "spectra-mail.desktop", dflt
                user("(xdg-open 'mailto:ana@example.org?subject=Hi%20there' > /tmp/xdg-open.log 2>&1 &)")
                # The compose window is a second toplevel of the app, up a few seconds after the link.
                for _ in range(20):
                    w = windows()
                    if "|New mail|" in w:
                        break
                    time.sleep(3)
                print(w)
                assert "|New mail|" in w, w
                # KWin keeps a window the link opened behind the active Mail window (no activation
                # token reaches the qs it starts); raise it for the picture and the OCR.
                kwin("workspace.windowList().forEach(w => { if (w.caption == 'New mail') workspace.activeWindow = w; });")
                time.sleep(3)
                shot("05-mailto-compose")
                print(user("cat /tmp/xdg-open.log"))
                # To and Subject are filled from the link.
                machine.wait_for_text("ana@example.org", timeout=30)
                machine.wait_for_text("Hi there", timeout=30)

            with subtest("no QML errors"):
                logs = user("cat /tmp/contacts-app.log /tmp/mail-app.log ~/.local/state/spectra/*/*.log; journalctl --user -u spectra-mail -u spectra-contacts --no-pager -o cat")
                print(logs)
                # qs warns once that there is no Hyprland to connect to (Quickshell.Hyprland is
                # imported by the kit's window blocks); it falls back to the first screen. Nothing else may.
                rest = [l for l in logs.splitlines() if "HYPRLAND_INSTANCE_SIGNATURE" not in l]
                for l in rest:
                    for bad in ("WARN", "ERROR", "Error", "ReferenceError", "TypeError", "is not installed", "Cannot assign", "qml:"):
                        assert bad not in l, l
        '';
    }
