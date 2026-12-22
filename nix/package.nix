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
    callPackage,
    spectra-workspace ? callPackage ./workspace.nix {},
    spectra-qml-kit ? callPackage ((import ./sources.nix).kit + "/qml/nix/package.nix") {},
}:
stdenvNoCC.mkDerivation {
    pname = "spectra-mail";
    version = (lib.importTOML ../crates/mail-service/Cargo.toml).package.version;

    src = lib.fileset.toSource {
        root = ./..;
        fileset = lib.fileset.unions [../shell ../links.txt ./spectra-mail.svg];
    };

    nativeBuildInputs = [makeWrapper copyDesktopItems];
    dontWrapQtApps = true;

    desktopItems = [
        (makeDesktopItem {
            name = "spectra-mail";
            desktopName = "Spectra Mail";
            genericName = "Mail";
            comment = "Many mail accounts at once: unified and per-account inboxes, Proton through Bridge";
            exec = "spectra-mail app open";
            icon = "spectra-mail";
            categories = ["Network" "Email"];
            startupWMClass = "spectra-mail"; # the app's app id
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
        install -Dm644 nix/spectra-mail.svg $out/share/icons/hicolor/scalable/apps/spectra-mail.svg
        wrapProgram $out/bin/spectra-mail \
          --set-default SPECTRA_QS ${quickshell}/bin/qs \
          --set-default SPECTRA_MAIL $out/bin/spectra-mail \
          --set-default SPECTRA_MAIL_SHELL_DIR $out/share/spectra-mail/shell \
          --suffix PATH : ${lib.makeBinPath [xdg-utils]}
        runHook postInstall
    '';

    passthru = {inherit spectra-workspace;};

    meta = {
        description = "Spectra Mail: many mail accounts at once (IMAP/SMTP, Proton through Bridge), unified and per-account inboxes, with the Mail window (works with or without the Spectra shell)";
        license = lib.licenses.gpl3Only;
        mainProgram = "spectra-mail";
    };
}
