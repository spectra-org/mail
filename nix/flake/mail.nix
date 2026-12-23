{inputs, ...}: {
    # The mail app: service, CLI and the Mail window; its home-manager and NixOS modules
    # (with or without the shell; Contacts with them); the budget probe (M7) on fake servers, the list probe.
    flake.lib.docs.fragments.mail = ../../docs;
    # With Contacts from the flake's input (M21); nix/home and nix/nixos take flake.lock's.
    flake.homeManagerModules = rec {
        default = {imports = [../home/mail.nix "${inputs.contacts}/nix/home"];};
        spectra-mail = default;
    };
    flake.nixosModules = rec {
        default = {imports = [../nixos/mail.nix "${inputs.contacts}/nix/nixos"];};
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
        html = config.packages.spectra-mail-html;
        htmlQml = "${html}/${html.qmlPath}";
        # The demo's HTML mail through the service's pipeline (content::tests),
        # as JSON: what the HTML probe loads.
        galleryHtml = ws.craneLib.mkCargoDerivation (ws.commonArgs
            // {
                pname = "spectra-mail-gallery-html";
                CARGO_PROFILE = "";
                cargoArtifacts = ws.devDeps;
                doInstallCargoArtifacts = false;
                buildPhaseCargoCommand = "MAIL_GALLERY_HTML=$PWD/gallery-html.json cargoWithProfile test --locked -p spectra-mail --lib content::tests::export_for_the_gallery -- --ignored";
                installPhaseCommand = "cp gallery-html.json $out";
            });
        galleryPictures = ws.craneLib.mkCargoDerivation (ws.commonArgs
            // {
                pname = "spectra-mail-gallery-pictures";
                CARGO_PROFILE = "";
                cargoArtifacts = ws.devDeps;
                doInstallCargoArtifacts = false;
                buildPhaseCargoCommand = "MAIL_GALLERY_PICTURES=$PWD/gallery-pictures.json cargoWithProfile test --locked -p spectra-mail --lib content::pictures_tests::export_pictures_for_the_gallery";
                installPhaseCommand = "cp gallery-pictures.json $out";
            });
        tree = pkgs.callPackage ../linked.nix {spectra-qml-kit = kit;} (lib.fileset.toSource {
            root = ../..;
            fileset = lib.fileset.unions [../../shell ../../tools/budget-probe ../../tools/gallery ../../tools/lib ../../links.txt];
        });
    in {
        packages.spectra-mail = pkgs.callPackage ../package.nix {
            spectra-workspace = ws;
            spectra-qml-kit = kit;
            spectra-mail-html = html;
        };
        # `nix run github:spectra-org/mail -- app open`, `nix profile install github:spectra-org/mail`.
        packages.default = config.packages.spectra-mail;
        packages.spectra-mail-html = pkgs.callPackage ../html.nix {};
        # Bridge with Proton's categories (M24 CS2; on with PROTON_BRIDGE_CATEGORIES=1).
        packages.protonmail-bridge-categories = pkgs.callPackage ../bridge {};
        # Isolated by hand (the build sandbox: no network, no session bus):
        # two fake servers on 127.0.0.1, the service, the window on Xvfb;
        # then five `j` steps (StepProbe), which must settle.
        checks.budget-probe =
            pkgs.runCommand "budget-probe" {
                nativeBuildInputs = with pkgs; [bash coreutils gawk gnugrep gnused iproute2 procps xvfb quickshell];
                LANG = "C.UTF-8";
                FONTCONFIG_FILE = pkgs.makeFontsConf {fontDirectories = ["${kit}/assets/fonts"];};
            } ''
                export HOME=$TMPDIR TMPDIR=$TMPDIR
                # No GL here: the software renderer draws the frames the probe waits for.
                QT_QUICK_BACKEND=software SPECTRA_MAIL=${ws}/bin/spectra-mail SPECTRA_MAIL_FAKE=${ws}/bin/spectra-mail-fake QS=${pkgs.quickshell}/bin/qs \
                  SPECTRA_MAIL_SHELL_DIR=${tree}/shell SPECTRA_MAIL_HTML_QML=${htmlQml} PROBE_STEPS=5 \
                  bash ${tree}/tools/budget-probe/run.sh
                touch $out
            '';
        # The mail list under real input (tools/gallery/list-probe.qml): the
        # wheel scrolls it, `j` keeps the row in view, a drag carries mail.
        checks.list-probe =
            pkgs.runCommand "list-probe" {
                nativeBuildInputs = with pkgs; [bash coreutils gnugrep gnused iproute2 xvfb quickshell];
                LANG = "C.UTF-8";
                FONTCONFIG_FILE = pkgs.makeFontsConf {fontDirectories = ["${kit}/assets/fonts"];};
            } ''
                export HOME=$TMPDIR TMPDIR=$TMPDIR
                GALLERY_ENTRY=list-probe.qml SPECTRA_MAIL_HTML_QML=${htmlQml} QT_QUICK_BACKEND=software QS=${pkgs.quickshell}/bin/qs SPECTRA_FONT_DIR=${kit}/assets/fonts \
                  bash ${tree}/tools/gallery/render.sh $TMPDIR/out flat MailWindow
                touch $out
            '';
        # Tab through compose and the inline reply (tools/gallery/tab-probe.qml):
        # every field reaches the text, Shift+Tab comes back, Tab takes a completion.
        checks.tab-probe =
            pkgs.runCommand "tab-probe" {
                nativeBuildInputs = with pkgs; [bash coreutils gnugrep gnused iproute2 xvfb quickshell];
                LANG = "C.UTF-8";
                FONTCONFIG_FILE = pkgs.makeFontsConf {fontDirectories = ["${kit}/assets/fonts"];};
            } ''
                export HOME=$TMPDIR TMPDIR=$TMPDIR
                GALLERY_ENTRY=tab-probe.qml SPECTRA_MAIL_HTML_QML=${htmlQml} QT_QUICK_BACKEND=software QS=${pkgs.quickshell}/bin/qs SPECTRA_FONT_DIR=${kit}/assets/fonts \
                  bash ${tree}/tools/gallery/render.sh $TMPDIR/out flat Compose
                touch $out
            '';
        # The To field's chips under real keys (tools/gallery/chips-probe.qml, M22):
        # comma, Enter, Tab and paste make chips, Backspace selects and removes,
        # an invalid address blocks Send, the draft stays plain text.
        checks.chips-probe =
            pkgs.runCommand "chips-probe" {
                nativeBuildInputs = with pkgs; [bash coreutils gnugrep gnused iproute2 xvfb quickshell];
                LANG = "C.UTF-8";
                FONTCONFIG_FILE = pkgs.makeFontsConf {fontDirectories = ["${kit}/assets/fonts"];};
            } ''
                export HOME=$TMPDIR TMPDIR=$TMPDIR
                GALLERY_ENTRY=chips-probe.qml SPECTRA_MAIL_HTML_QML=${htmlQml} QT_QUICK_BACKEND=software QS=${pkgs.quickshell}/bin/qs SPECTRA_FONT_DIR=${kit}/assets/fonts \
                  bash ${tree}/tools/gallery/render.sh $TMPDIR/out flat Chips
                touch $out
            '';
        # The contact card (tools/gallery/card-probe.qml, M19): opens from a name,
        # stays in the window, the right actions per state, Esc and outside close it.
        checks.card-probe =
            pkgs.runCommand "card-probe" {
                nativeBuildInputs = with pkgs; [bash coreutils gnugrep gnused iproute2 xvfb quickshell];
                LANG = "C.UTF-8";
                FONTCONFIG_FILE = pkgs.makeFontsConf {fontDirectories = ["${kit}/assets/fonts"];};
            } ''
                export HOME=$TMPDIR TMPDIR=$TMPDIR
                GALLERY_ENTRY=card-probe.qml SPECTRA_MAIL_HTML_QML=${htmlQml} QT_QUICK_BACKEND=software QS=${pkgs.quickshell}/bin/qs SPECTRA_FONT_DIR=${kit}/assets/fonts \
                  bash ${tree}/tools/gallery/render.sh $TMPDIR/out flat Card
                touch $out
            '';
        # Fixture pictures in HtmlView at several pane widths (tools/gallery/img-probe.qml):
        # each is drawn in the shape of its bitmap.
        checks.img-probe =
            pkgs.runCommand "img-probe" {
                nativeBuildInputs = with pkgs; [bash coreutils gnugrep gnused iproute2 xvfb quickshell];
                LANG = "C.UTF-8";
                FONTCONFIG_FILE = pkgs.makeFontsConf {fontDirectories = ["${kit}/assets/fonts"];};
            } ''
                export HOME=$TMPDIR TMPDIR=$TMPDIR
                GALLERY_ENTRY=img-probe.qml GALLERY_PICTURES=${galleryPictures} SPECTRA_MAIL_HTML_QML=${htmlQml} QT_QUICK_BACKEND=software \
                  QS=${pkgs.quickshell}/bin/qs SPECTRA_FONT_DIR=${kit}/assets/fonts \
                  bash ${tree}/tools/gallery/render.sh $TMPDIR/out flat Img
                touch $out
            '';
        # Every demo HTML mail in HtmlView (tools/gallery/html-probe.qml, M15):
        # laid out at a wide and a narrow pane, no text squeezed into a column.
        checks.html-probe =
            pkgs.runCommand "html-probe" {
                nativeBuildInputs = with pkgs; [bash coreutils gnugrep gnused iproute2 xvfb quickshell];
                LANG = "C.UTF-8";
                FONTCONFIG_FILE = pkgs.makeFontsConf {fontDirectories = ["${kit}/assets/fonts"];};
            } ''
                export HOME=$TMPDIR TMPDIR=$TMPDIR
                GALLERY_ENTRY=html-probe.qml GALLERY_HTML=${galleryHtml} SPECTRA_MAIL_HTML_QML=${htmlQml} QT_QUICK_BACKEND=software \
                  QS=${pkgs.quickshell}/bin/qs SPECTRA_FONT_DIR=${kit}/assets/fonts \
                  bash ${tree}/tools/gallery/render.sh $TMPDIR/out flat Html
                touch $out
            '';
    };
}
