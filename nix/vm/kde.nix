# Mail and Contacts as plain apps on Plasma 6 (KWin, Wayland), KWallet as the
# keyring: SDDM login with the password (pam_kwallet unlocks the wallet), both
# windows as KWin toplevels without a desktop title bar (their own buttons close them) and without QML errors, a secret stored through Mail's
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
                memorySize = 3072;
                cores = 1;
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
            programs.ydotool.enable = true;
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

            def kwin_js(mark):
                return ("workspace.windowList().forEach(w => print('" + mark + "|' + w.resourceClass + '|' + w.caption + '|' + w.desktopFileName + '|' + w.normalWindow + '|' + w.frameGeometry.width + 'x' + w.frameGeometry.height + '|' + w.frameGeometry.x + ',' + w.frameGeometry.y + '|min=' + w.minimized + '|active=' + w.active + '|layer=' + w.layer + '|dec=' + (w.frameGeometry.height - w.clientGeometry.height)));"
                        "print('" + mark + "CUR|' + workspace.cursorPos.x + '|' + workspace.cursorPos.y);")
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
                # KWin's own list of toplevels, through a script it runs and logs (a marker per call).
                mark = f"WIN{kwin_n[0] + 1}"
                kwin(kwin_js(mark))
                return machine.succeed(f"journalctl -b --no-pager | grep -a '{mark}' | sed 's/.*{mark}/{mark}/'")

            def win(caption, cls=False):
                # {x, y, w, h, active, nb: no title bar (frame = client)} of the toplevel titled `caption`, or None.
                for l in windows().splitlines():
                    p = l.split("|")
                    if len(p) > 10 and (caption in p[1] if cls else p[2] == caption):
                        w, h = p[5].split("x")
                        x, y = p[6].split(",")
                        return dict(x=float(x), y=float(y), w=float(w), h=float(h), active=p[8] == "active=true", nb=p[10] == "dec=0")
                return None

            def pointer():
                for l in windows().splitlines():
                    if "CUR|" in l:
                        _, x, y = l.split("|")
                        return float(x), float(y)

            def click_at(x, y):
                # ydotool moves relatively (and libinput scales it): move, read KWin's cursor, correct.
                user_ydo("mousemove -x -4000 -y -4000")
                gain = 1.0
                cx, cy = pointer()
                for _ in range(10):
                    if abs(cx - x) <= 3 and abs(cy - y) <= 3:
                        break
                    dx, dy = int((x - cx) / gain), int((y - cy) / gain)
                    user_ydo(f"mousemove -x {dx} -y {dy}")
                    nx, ny = pointer()
                    asked, moved = abs(dx) + abs(dy), abs(nx - cx) + abs(ny - cy)
                    if asked > 20 and moved > 0:
                        gain = moved / asked
                    cx, cy = nx, ny
                else:
                    raise Exception(f"the pointer did not reach {x},{y}: at {cx},{cy}")
                user_ydo("click 0xC0")

            def user_ydo(args):
                machine.succeed("YDOTOOL_SOCKET=/run/ydotoold/socket ydotool " + args)

            def shot(name):
                machine.screenshot(name)

            machine.start()
            machine.wait_for_unit("multi-user.target")
            machine.wait_for_unit("radicale.service")
            # The greeter by process, not by OCR (a software-rendered runner is slow).
            machine.wait_until_succeeds("pgrep -f sddm-greeter", timeout=300)
            time.sleep(15)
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

            with subtest("the login gate saw the wallet unlocked and started Mail and Contacts"):
                machine.wait_until_succeeds(
                    "su alice -s /bin/sh -c " + shlex.quote(ENV + "systemctl --user is-active spectra-mail spectra-contacts"), timeout=120)
                print(user("journalctl --user -u spectra-mail-autostart --no-pager -o cat"))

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
                # No desktop title bar (WC1): KWin draws no frame and the window has its own buttons;
                # the close button at the header's right end really closes (hides) it.
                g = win("Spectra Contacts")
                print(g)
                assert g and g["nb"], g
                click_at(g["x"] + g["w"] - 29, g["y"] + 28)
                for _ in range(10):
                    if win("Spectra Contacts") is None:
                        break
                    time.sleep(2)
                else:
                    shot("03b-contacts-close-failed")
                    raise Exception("Contacts' own close button did not close its window: " + str(g))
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

            with subtest("Mail is the mailto: default and a mailto: link opens a compose window"):
                dflt = user("xdg-mime query default x-scheme-handler/mailto").strip()
                print(dflt)
                assert dflt == "spectra-mail.desktop", dflt
                user("(xdg-open 'mailto:ana@example.org?subject=Hi%20there' > /tmp/xdg-open.log 2>&1 &)")
                # The compose window is a second toplevel of the app: KWin's own list is the gate
                # (no OCR: a software-rendered runner is slow), waited for by state, not by sleeps.
                for _ in range(60):
                    c = win("New mail")
                    if c:
                        break
                    time.sleep(3)
                print(c)
                assert c, "no compose window after the mailto: link"
                # Its own title bar is the app's (WC1), whoever raised it.
                assert c["nb"], c
                # The link's activation token should bring it to the front; the desktop hands one to
                # a launched app only when the entry asks for startup notification and the launcher
                # had input focus, which a script cannot fake: reported, not a gate.
                for _ in range(5):
                    c = win("New mail")
                    if c and c["active"]:
                        break
                    time.sleep(2)
                print("compose window active:", c and c["active"])
                shot("05-mailto-compose")
                print(user("cat /tmp/xdg-open.log"))

            with subtest("the compose and Mail windows close through their own buttons"):
                c = win("New mail")
                assert c["nb"], c
                # Raised for the click only (it may sit behind Mail, see above).
                kwin("workspace.windowList().forEach(w => { if (w.caption == 'New mail') workspace.activeWindow = w; });")
                time.sleep(2)
                click_at(c["x"] + c["w"] - 32, c["y"] + 27)
                for _ in range(10):
                    if win("New mail") is None:
                        break
                    time.sleep(2)
                else:
                    shot("06-compose-close-failed")
                    raise Exception("the compose window's own close button did not close it: " + str(c))
                m = win("Mail")
                print(m)
                assert m and m["nb"], m
                click_at(m["x"] + m["w"] - 30, m["y"] + 32)
                for _ in range(10):
                    if win("Mail") is None:
                        break
                    time.sleep(2)
                else:
                    shot("07-mail-close-failed")
                    raise Exception("Mail's own close button did not close its window: " + str(m))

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
