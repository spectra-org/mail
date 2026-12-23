# programs.spectra.mail: the mail app, with or without the shell. Proton
# through Proton Mail Bridge: proton.runBridge adds Bridge and its user unit.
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
        unit = cfg: {
            description = "Spectra mail service";
            exec = "${cfg.package}/bin/spectra-mail serve";
            atLogin = cfg.autostart;
        };
    };
    cfg = config.programs.spectra.mail;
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
            advanced.services.manage its unit is wanted by graphical-session.target).'';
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
                user unit `spectra-mail-bridge`. Its first sign-in: `protonmail-bridge --cli`
                in a terminal while the unit is stopped. Off: Mail uses a Bridge you run yourself
                (`services.protonmail-bridge`, Bridge's own app).'';
        };
        bridgePackage = lib.mkOption {
            type = lib.types.package;
            default = pkgs.protonmail-bridge;
            defaultText = lib.literalExpression "pkgs.protonmail-bridge";
            description = "The Proton Mail Bridge package runBridge uses.";
        };
    };

    config = lib.mkMerge [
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
                    Restart = "on-failure";
                };
                Install.WantedBy = ["graphical-session.target"];
            };
            # The service starts and signs in through the unit's Bridge (M12).
            systemd.user.services.spectra-mail.Unit.After = lib.mkIf config.programs.spectra.advanced.services.manage ["spectra-mail-bridge.service"];
        })
    ];
}
