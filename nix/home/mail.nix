# programs.spectra.mail: the mail app, with or without the shell. Proton
# through Proton Mail Bridge: proton.runBridge adds Bridge and its user unit.
# At login nothing starts before the keyring is unlocked (the lock screen may
# unlock it later): spectra-mail-autostart waits, then starts the units.
{
    config,
    lib,
    pkgs,
    ...
}: let
    app = import ((import ../sources.nix).kit + "/nix/modules/lib/app.nix") {
        name = "mail";
        file = "mail.toml";
        package = ../package.nix;
        options = ../options/generated/mail.nix;
        example = ''{ html.look = "adapted"; proton.bridge = "find"; }'';
        what = ''
            the mail app: spectra-mail, many accounts at once (IMAP/SMTP, Proton
            through Bridge) with its window (with or without the shell)'';
        check = cfg: "${cfg.package}/bin/spectra-mail config check";
        unit = cfg: {
            description = "Spectra mail service";
            exec = "${cfg.package}/bin/spectra-mail serve";
        };
    };
    cfg = config.programs.spectra.mail;
    # Proton's categories (M24 CS2): the unit's Bridge serves them unless
    # `settings.proton.categories.enable = false`.
    categories = cfg.settings.proton.categories.enable or true;
    contacts = config.programs.spectra.contacts;
    manage = config.programs.spectra.advanced.services.manage;
    # Started once the keyring is unlocked (spectra-mail-autostart).
    atLogin =
        lib.optionals (cfg.autostart && manage) (
            ["spectra-mail.service"]
            ++ lib.optional (contacts.enable && cfg.contacts.enable) "spectra-contacts.service"
        )
        ++ lib.optional cfg.proton.runBridge "spectra-mail-bridge.service";
    # The configured spellcheck languages, else the session's (home.language.base).
    langs = let
        set = cfg.settings.compose.spellcheck or null;
        b = config.home.language.base or null;
        base =
            if b == null
            then ""
            else lib.head (lib.splitString "." b);
    in
        if set != null && set != []
        then lib.toList set
        else lib.optional (base != "" && base != "C") base;
in {
    imports = [app];

    options.programs.spectra.mail.autostart = lib.mkOption {
        type = lib.types.bool;
        default = true;
        description = ''
            Start the mail service with the session, not only when the window opens,
            so new mail comes as a notification from login on (with
            advanced.services.manage its unit starts with graphical-session.target, once
            the keyring is unlocked: `spectra-mail-autostart` waits for that, so an
            autologin whose lock screen unlocks the keyring gets no keyring prompt).'';
    };

    options.programs.spectra.mail.contacts.enable = lib.mkOption {
        type = lib.types.bool;
        default = true;
        description = ''
            Bring Spectra Contacts along (M21): enables `programs.spectra.contacts`
            (set that to false to keep it off), points Mail at its binary and, with
            `autostart`, starts its service at login too, so completion is ready.'';
    };
    options.programs.spectra.mail.defaultMailClient = lib.mkOption {
        type = lib.types.bool;
        default = true;
        description = ''
            Make Mail the handler of mailto: links (`xdg.mimeApps.defaultApplications`).
            Takes effect only with `xdg.mimeApps.enable`, which this module leaves alone
            (it would take mimeapps.list over from KDE or GNOME); else pick Mail in the
            desktop's default applications.'';
    };

    options.programs.spectra.mail.spellcheck.dictionaries = lib.mkOption {
        type = lib.types.listOf lib.types.package;
        default = lib.filter (d: d != null) (map (l: pkgs.hunspellDicts.${l} or null) langs);
        defaultText = lib.literalMD "the Hunspell dictionaries (`pkgs.hunspellDicts`) of `settings.compose.spellcheck`, else of `home.language.base`";
        example = lib.literalExpression "[pkgs.hunspellDicts.de_DE pkgs.hunspellDicts.en_GB-ise]";
        description = ''
            Spellcheck dictionaries for the compose window, besides the package's en_US.
            A language without one shows "no dictionary" on its chip.'';
    };
    options.programs.spectra.mail.proton = {
        runBridge = lib.mkOption {
            type = lib.types.bool;
            default = false;
            description = ''
                Run Proton Mail Bridge (needs a paid Proton plan and a keyring) as the
                user unit `spectra-mail-bridge`; sign in from the window (Accounts › Add account
                with your Proton address). Off: Mail uses a Bridge you run yourself
                (`services.protonmail-bridge`, Bridge's own app).'';
        };
        bridgePackage = lib.mkOption {
            type = lib.types.package;
            # Upstream's behaviour unless PROTON_BRIDGE_CATEGORIES=1 (the unit sets it).
            default = pkgs.callPackage ../bridge {};
            defaultText = lib.literalMD "Mail's patch of `pkgs.protonmail-bridge` (Proton's categories over IMAP, M24)";
            description = "The Proton Mail Bridge package runBridge uses.";
        };
    };

    config = lib.mkMerge [
        (lib.mkIf (cfg.enable && cfg.contacts.enable) {
            programs.spectra.contacts.enable = lib.mkDefault true;
        })
        # Mail finds Contacts by its binary, not through PATH.
        (lib.mkIf (cfg.enable && contacts.enable) (let
            bin = "SPECTRA_CONTACTS=${contacts.package}/bin/spectra-contacts";
        in {
            home.sessionVariables.SPECTRA_CONTACTS = "${contacts.package}/bin/spectra-contacts";
            systemd.user.services = lib.mkIf manage {
                spectra-mail.Service.Environment = [bin];
            };
        }))
        (lib.mkIf (cfg.enable && cfg.defaultMailClient) {
            xdg.mimeApps.defaultApplications."x-scheme-handler/mailto" = lib.mkDefault ["spectra-mail.desktop"];
        })
        # The window and the CLI start the unit instead of a second service
        # (the kit's common module sets it only for the shell's apps).
        (lib.mkIf (cfg.enable && manage) {
            systemd.user.sessionVariables.SPECTRA_SERVICES = "systemd";
            home.sessionVariables.SPECTRA_SERVICES = "systemd";
        })
        # In the profile (XDG_DATA_DIRS) for a service the window starts, and named for the unit's.
        (lib.mkIf cfg.enable {
            home.packages = cfg.spellcheck.dictionaries;
            systemd.user.services.spectra-mail.Service.Environment = lib.mkIf (config.programs.spectra.advanced.services.manage && cfg.spellcheck.dictionaries != []) [
                "SPECTRA_MAIL_DICTS=${lib.concatMapStringsSep ":" (d: "${d}/share/hunspell") cfg.spellcheck.dictionaries}"
            ];
        })
        (lib.mkIf (cfg.enable && cfg.proton.runBridge) {
            home.packages = [cfg.proton.bridgePackage];
            systemd.user.services.spectra-mail-bridge = {
                Unit = {
                    Description = "Proton Mail Bridge for Spectra Mail";
                    After = ["graphical-session.target"];
                    PartOf = ["graphical-session.target"];
                };
                Service = {
                    # --grpc: Mail signs in through it (M12); no window.
                    ExecStart = "${cfg.proton.bridgePackage}/bin/protonmail-bridge --grpc --no-window";
                    Environment = lib.optional categories "PROTON_BRIDGE_CATEGORIES=1";
                    Restart = "on-failure";
                };
            };
            # The service starts and signs in through the unit's Bridge (M12).
            systemd.user.services.spectra-mail.Unit.After = lib.mkIf config.programs.spectra.advanced.services.manage ["spectra-mail-bridge.service"];
        })
        # Contacts comes along so the first completion has no cold start; Bridge
        # reads its vault key from the keyring as it starts.
        (lib.mkIf (cfg.enable && atLogin != []) {
            systemd.user.services.spectra-mail-autostart = {
                Unit = {
                    Description = "Spectra Mail: its services at login, once the keyring is unlocked";
                    After = ["graphical-session.target"];
                    PartOf = ["graphical-session.target"];
                };
                Service = {
                    Type = "oneshot";
                    # Until the lock screen (or the user) unlocks it.
                    TimeoutStartSec = "infinity";
                    ExecStart = [
                        "${cfg.package}/bin/spectra-mail wait-keyring"
                        "${pkgs.systemd}/bin/systemctl --user start --no-block ${lib.concatStringsSep " " atLogin}"
                    ];
                };
                Install.WantedBy = ["graphical-session.target"];
            };
        })
    ];
}
