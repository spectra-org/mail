# programs.spectra.mail on NixOS without home-manager (M21): the package (its
# desktop entry, the mailto: handler) and the user unit for every user. Config
# files stay per user (~/.config/spectra/mail.toml, or home-manager).
{
    config,
    lib,
    pkgs,
    ...
}: let
    cfg = config.programs.spectra.mail;
    contacts = config.programs.spectra.contacts;
in {
    key = "spectra/nixos/mail";
    options.programs.spectra.mail = {
        enable = lib.mkEnableOption "the mail app: spectra-mail (service, CLI, window), with Contacts";
        package = lib.mkOption {
            type = lib.types.package;
            default = pkgs.callPackage ../package.nix {};
            defaultText = lib.literalExpression "pkgs.callPackage <mail>/nix/package.nix { }";
            description = "The spectra-mail package.";
        };
        autostart = lib.mkOption {
            type = lib.types.bool;
            default = true;
            description = "Start the mail service (and Contacts' with it) at login, so new mail comes as a notification.";
        };
        contacts.enable = lib.mkOption {
            type = lib.types.bool;
            default = true;
            description = "Bring Spectra Contacts along: enables `programs.spectra.contacts` and points Mail at it.";
        };
        defaultMailClient = lib.mkOption {
            type = lib.types.bool;
            default = true;
            description = "Make Mail the system's default handler of mailto: links (a user's own pick wins).";
        };
    };
    config = lib.mkIf cfg.enable (lib.mkMerge [
        {
            environment.systemPackages = [cfg.package];
            systemd.user.services.spectra-mail = {
                description = "Spectra mail service";
                after = ["graphical-session.target"];
                partOf = ["graphical-session.target"];
                # The session's programs (xdg-open's handlers, protonmail-bridge), not only the unit's few.
                path = ["/etc/profiles/per-user/%u" "/run/current-system/sw"];
                wantedBy = lib.optional cfg.autostart "graphical-session.target";
                environment.SPECTRA_SERVICES = "systemd";
                serviceConfig = {
                    Type = "exec";
                    ExecStart = "${cfg.package}/bin/spectra-mail serve";
                    Restart = "on-failure";
                    RestartSec = "5s";
                };
            };
            environment.sessionVariables.SPECTRA_SERVICES = "systemd";
            xdg.mime.defaultApplications = lib.mkIf cfg.defaultMailClient {
                "x-scheme-handler/mailto" = lib.mkDefault "spectra-mail.desktop";
            };
        }
        (lib.mkIf cfg.contacts.enable {programs.spectra.contacts.enable = lib.mkDefault true;})
        (lib.mkIf contacts.enable {
            systemd.user.services.spectra-mail.environment.SPECTRA_CONTACTS = "${contacts.package}/bin/spectra-contacts";
            environment.sessionVariables.SPECTRA_CONTACTS = "${contacts.package}/bin/spectra-contacts";
            systemd.user.services.spectra-contacts.wantedBy = lib.mkIf (cfg.contacts.enable && cfg.autostart) ["graphical-session.target"];
        })
    ]);
}
