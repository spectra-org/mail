# A login whose keyring stays locked until later (an autologin whose lock
# screen unlocks GNOME Keyring): at graphical-session.target only
# spectra-mail-autostart runs, waiting; Mail and Contacts are not started and
# nothing asks the keyring to unlock (no Unlock, no prompt on the bus). Once
# the collection is unlocked from outside with its password (as
# pam_gnome_keyring does), the gate starts both and Mail goes online with the
# password from the keyring. Installed through the flake's NixOS module.
{
    pkgs,
    nixosModule,
    spectra-workspace,
}: let
    pass = "vm-keyring-pw";
    py = pkgs.python3.withPackages (p: [p.dbus-python]);
    # gnome-keyring's own unlock with the password, no prompt (the PAM module's way).
    unlock = pkgs.writeText "unlock.py" ''
        import dbus
        b = dbus.SessionBus()
        s = b.get_object("org.freedesktop.secrets", "/org/freedesktop/secrets")
        _, session = s.OpenSession("plain", dbus.String("", variant_level=1),
                                   dbus_interface="org.freedesktop.Secret.Service")
        master = dbus.Struct((session, dbus.ByteArray(b""), dbus.ByteArray(b"${pass}"), "text/plain"),
                             signature="oayays")
        s.UnlockWithMasterPassword(dbus.ObjectPath("/org/freedesktop/secrets/collection/login"), master,
                                   dbus_interface="org.gnome.keyring.InternalUnsupportedGuiltRiddenInterface")
    '';
in
    pkgs.testers.runNixOSTest {
        name = "spectra-mail-keyring-locked";
        nodes.machine = {
            imports = [nixosModule];
            programs.spectra.mail.enable = true;
            services.gnome.gnome-keyring.enable = true;
            users.users.alice = {
                isNormalUser = true;
                uid = 1000;
            };
            # The session a compositor would start (its own target binds graphical-session.target).
            systemd.user.targets.vm-session = {
                bindsTo = ["graphical-session.target"];
                wants = ["graphical-session-pre.target"];
                after = ["graphical-session-pre.target"];
            };
            environment.systemPackages = with pkgs; [
                spectra-workspace
                libsecret
                dbus
                gnome-keyring
            ];
        };

        testScript = ''
            import shlex, time

            ENV = ("export XDG_RUNTIME_DIR=/run/user/1000 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus "
                   "HOME=/home/alice SPECTRA_SERVICES=systemd; ")

            def user(cmd, check=True):
                c = "su alice -s /bin/sh -c " + shlex.quote(ENV + "cd; " + cmd)
                return machine.succeed(c) if check else machine.execute(c)

            def state(unit):
                return user(f"systemctl --user is-active {unit}", check=False)[1].strip()

            def no_prompt():
                # Every call on the session bus so far: none asks to unlock, none prompts.
                bus = machine.succeed("cat /tmp/bus.log")
                for bad in ("member=Unlock\n", "member=Prompt\n", "member=CreateCollection\n", "Prompter"):
                    assert bad not in bus, bad
                machine.fail("pgrep -f '[g]cr-prompter'")

            machine.start()
            machine.wait_for_unit("multi-user.target")

            with subtest("a login keyring with a password and Mail's secret in it"):
                machine.succeed("install -d -o alice -m 700 /tmp/kr-setup")
                machine.succeed("su alice -s /bin/sh -c " + shlex.quote(
                    "export HOME=/home/alice XDG_RUNTIME_DIR=/tmp/kr-setup; cd; "
                    "dbus-run-session -- sh -c 'printf %s ${pass} | gnome-keyring-daemon --unlock --components=secrets --daemonize >/dev/null; "
                    "sleep 1; printf %s mail-pw | secret-tool store --label vm service spectra account mail/local'"))
                machine.succeed("test -s /home/alice/.local/share/keyrings/login.keyring")
                user_cfg = """enable = true
            [discover]
            ispdb = false
            [[accounts]]
            name = "local"
            kind = "imap"
            address = "alice@home.example"
            username = "alice"
            imap = { host = "127.0.0.1", port = 1143, security = "none" }
            smtp = { host = "127.0.0.1", port = 1025, security = "none" }
            """
                machine.succeed("install -d -o alice /home/alice/.config /home/alice/.config/spectra")
                machine.succeed(f"printf %s {shlex.quote(user_cfg)} > /home/alice/.config/spectra/mail.toml; chown alice /home/alice/.config/spectra/mail.toml")

            with subtest("the user's manager, its keyring started locked (no password at login)"):
                machine.succeed("loginctl enable-linger alice")
                machine.wait_for_unit("user@1000.service")
                machine.wait_until_succeeds("test -S /run/user/1000/bus", timeout=60)
                user("(dbus-monitor --session > /tmp/bus.log 2>&1 &)")
                time.sleep(2)
                locked = user("busctl --user get-property org.freedesktop.secrets /org/freedesktop/secrets/collection/login org.freedesktop.Secret.Collection Locked")
                print(locked)
                assert locked.strip() == "b true", locked
                user("(${spectra-workspace}/bin/spectra-mail-fake --security plain --imap 1143 --smtp 1025 --user alice --password mail-pw --seed 3 > /tmp/fake.log 2>&1 &)")

            with subtest("at login only the gate runs: nothing touches the keyring"):
                user("systemctl --user start --no-block vm-session.target")
                machine.wait_until_succeeds("su alice -s /bin/sh -c " + shlex.quote(ENV + "systemctl --user is-active graphical-session.target"), timeout=60)
                time.sleep(15)
                print(user("systemctl --user list-units 'spectra*' --all --no-pager"))
                assert state("spectra-mail-autostart") == "activating", state("spectra-mail-autostart")
                assert state("spectra-mail") == "inactive", state("spectra-mail")
                assert state("spectra-contacts") == "inactive", state("spectra-contacts")
                no_prompt()
                print(user("journalctl --user -u spectra-mail-autostart --no-pager -o cat"))

            with subtest("unlocked from outside: the gate starts Mail and Contacts"):
                user("${py}/bin/python3 ${unlock}")
                machine.wait_until_succeeds("su alice -s /bin/sh -c " + shlex.quote(ENV + "systemctl --user is-active spectra-mail spectra-contacts"), timeout=60)
                print(user("journalctl --user -u spectra-mail-autostart --no-pager -o cat"))
                assert state("spectra-mail-autostart") == "inactive", state("spectra-mail-autostart")
                machine.wait_until_succeeds("su alice -s /bin/sh -c " + shlex.quote(ENV + "spectra-mail status --json | grep -q '\"status\":\"online\"'"), timeout=90)
                print(user("spectra-mail status"))
                no_prompt()
                # The monitor saw the bus all along: the test's own unlock is in it.
                assert "member=UnlockWithMasterPassword" in machine.succeed("cat /tmp/bus.log")
        '';
    }
