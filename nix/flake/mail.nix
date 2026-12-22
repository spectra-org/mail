{
    # The mail app: service, CLI and the Mail window; its home-manager module
    # (with or without the shell's); the budget probe (M7) on fake servers.
    flake.lib.docs.fragments.mail = ../../docs;
    flake.homeManagerModules = rec {
        default = {imports = [../home];};
        spectra-mail = default;
    };
    perSystem = {
        config,
        inputs',
        lib,
        pkgs,
        ...
    }: let
        kit = inputs'.kit.packages.spectra-qml-kit;
        ws = config.packages.spectra-workspace;
        tree = pkgs.callPackage ../linked.nix {spectra-qml-kit = kit;} (lib.fileset.toSource {
            root = ../..;
            fileset = lib.fileset.unions [../../shell ../../tools/budget-probe ../../tools/lib ../../links.txt];
        });
    in {
        packages.spectra-mail = pkgs.callPackage ../package.nix {
            spectra-workspace = ws;
            spectra-qml-kit = kit;
        };
        # `nix run github:spectra-org/mail -- app open`, `nix profile install github:spectra-org/mail`.
        packages.default = config.packages.spectra-mail;
        # Isolated by hand (the build sandbox: no network, no session bus):
        # two fake servers on 127.0.0.1, the service, the window on Xvfb.
        checks.budget-probe =
            pkgs.runCommand "budget-probe" {
                nativeBuildInputs = with pkgs; [bash coreutils gawk gnugrep gnused iproute2 procps xvfb quickshell];
                LANG = "C.UTF-8";
                FONTCONFIG_FILE = pkgs.makeFontsConf {fontDirectories = ["${kit}/assets/fonts"];};
            } ''
                export HOME=$TMPDIR TMPDIR=$TMPDIR
                SPECTRA_MAIL=${ws}/bin/spectra-mail SPECTRA_MAIL_FAKE=${ws}/bin/spectra-mail-fake QS=${pkgs.quickshell}/bin/qs \
                  SPECTRA_MAIL_SHELL_DIR=${tree}/shell \
                  bash ${tree}/tools/budget-probe/run.sh
                touch $out
            '';
    };
}
