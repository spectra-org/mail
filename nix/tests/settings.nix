# Mail's typed settings written as mail.toml and checked by Mail's own binary, also with the
# shell on (whose `spectra config check` does not know mail). Returns a derivation: building it
# is the test.
{
    pkgs,
    home,
    mail,
}: let
    inherit (pkgs) lib;
    t = lib.types;
    any = lib.mkOption {
        type = t.attrsOf t.anything;
        default = {};
    };
    stubs = {
        options = {
            home.packages = lib.mkOption {
                type = t.listOf t.anything;
                default = [];
            };
            home.sessionVariables = any;
            xdg.configFile = any;
            xdg.mimeApps.defaultApplications = any;
            systemd.user.services = any;
            systemd.user.sessionVariables = any;
            warnings = lib.mkOption {
                type = t.listOf t.anything;
                default = [];
            };
            # The shell's module is not imported: only what the checker looks at, a binary that fails.
            programs.spectra.shell.enable = lib.mkOption {default = true;};
            programs.spectra.shell.package = lib.mkOption {
                default = pkgs.writeShellScriptBin "spectra" "echo the shell checked a mail file >&2; exit 1";
            };
        };
    };
    cfg =
        (lib.evalModules {
            modules = [
                stubs
                home
                {_module.args.pkgs = pkgs;}
                {
                    programs.spectra.mail = {
                        enable = true;
                        package = mail;
                        contacts.enable = false;
                        settings.compose.spellcheck = ["en_US" "de_DE"];
                        settings.proton.categories = {
                            show = ["social" "updates"];
                            notify = ["primary" "social"];
                        };
                    };
                }
            ];
        }).config;
    file = cfg.xdg.configFile."spectra/mail.toml".source;
in
    pkgs.runCommand "mail-settings-check" {nativeBuildInputs = [mail];} ''
        grep -q 'de_DE' ${file}
        printf 'no_such_key = 1\n' > bad.toml
        grep -q 'updates' ${file}
        spectra-mail config check ${file}
        if spectra-mail config check bad.toml 2>/dev/null; then echo "a bad mail.toml passed" >&2; exit 1; fi
        # Proton's categories live under [proton.categories] only.
        printf '[categories]\nshow = ["social"]\n' > old.toml
        if spectra-mail config check old.toml 2>/dev/null; then echo "a top-level [categories] passed" >&2; exit 1; fi
        printf '[proton.categories]\nshow = ["cats"]\n' > cats.toml
        if spectra-mail config check cats.toml 2>/dev/null; then echo "an unknown category passed" >&2; exit 1; fi
        touch $out
    ''
