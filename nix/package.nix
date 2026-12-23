# spectra-mail: the mail service, its CLI and the Mail window; usable without
# Spectra. Proton Mail Bridge comes from the module (proton.runBridge) or the user.
{
    lib,
    stdenvNoCC,
    makeWrapper,
    makeDesktopItem,
    copyDesktopItems,
    quickshell,
    xdg-utils,
    hunspellDicts,
    # Spellcheck dictionaries always there (the home module adds the configured ones).
    dictionaries ? [hunspellDicts.en_US],
    callPackage,
    spectra-workspace ? callPackage ./workspace.nix {},
    spectra-qml-kit ? callPackage ((import ./sources.nix).kit + "/qml/nix/package.nix") {},
    # The HTML view (M15): a QML module qs finds through QML_IMPORT_PATH.
    spectra-mail-html ? callPackage ./html.nix {},
}:
stdenvNoCC.mkDerivation {
    pname = "spectra-mail";
    version = (lib.importTOML ../crates/mail-service/Cargo.toml).package.version;

    src = lib.fileset.toSource {
        root = ./..;
        fileset = lib.fileset.unions [../shell ../links.txt ./icon-template.svg];
    };

    nativeBuildInputs = [makeWrapper copyDesktopItems];
    dontWrapQtApps = true;

    desktopItems = [
        (makeDesktopItem {
            name = "spectra-mail";
            desktopName = "Spectra Mail";
            genericName = "Mail";
            comment = "Many mail accounts at once: unified and per-account inboxes, Proton through Bridge";
            # A mailto: URL opens a new mail: the desktop's mail handler.
            exec = "spectra-mail app open %u";
            mimeTypes = ["x-scheme-handler/mailto"];
            icon = "spectra-mail";
            categories = ["Network" "Email"];
            startupWMClass = "spectra-mail"; # the app's app id
            # Without it KDE and GNOME hand the launched process no activation token.
            startupNotify = true;
        })
    ];

    dontConfigure = true;
    dontBuild = true;
    installPhase = ''
        runHook preInstall
        install -Dm755 ${spectra-workspace}/bin/spectra-mail $out/bin/spectra-mail
        mkdir -p $out/share/spectra-mail
        # xdg-open opens attachments and links; the session's own comes first.
        # The window and the kit it links to (core, blocks, motion, Look, fonts) as files.
        ${spectra-qml-kit.linkIn} shell
        cp -rL shell $out/share/spectra-mail/shell
        chmod -R u+w $out/share/spectra-mail/shell
        ${spectra-qml-kit.installIcon} nix/icon-template.svg spectra-mail $out
        wrapProgram $out/bin/spectra-mail \
          --set-default SPECTRA_QS ${quickshell}/bin/qs \
          --set-default SPECTRA_MAIL $out/bin/spectra-mail \
          --set-default SPECTRA_MAIL_SHELL_DIR $out/share/spectra-mail/shell \
          --prefix QML_IMPORT_PATH : ${spectra-mail-html}/${spectra-mail-html.qmlPath} \
          --suffix PATH : ${lib.makeBinPath [xdg-utils]} \
          --suffix SPECTRA_MAIL_DICTS : ${lib.concatMapStringsSep ":" (d: "${d}/share/hunspell") dictionaries}
        runHook postInstall
    '';

    passthru = {inherit spectra-workspace spectra-mail-html;};

    meta = {
        description = "Spectra Mail: many mail accounts at once (IMAP/SMTP, Proton through Bridge), unified and per-account inboxes, with the Mail window (works with or without the Spectra shell)";
        license = lib.licenses.gpl3Only;
        mainProgram = "spectra-mail";
    };
}
