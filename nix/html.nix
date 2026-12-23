# Spectra.Mail.Html (M15): the QML plugin that draws HTML mail with
# litehtml. Built against the Qt quickshell uses (one nixpkgs).
{
    lib,
    stdenv,
    cmake,
    ninja,
    qt6,
    litehtml,
    gumbo,
}:
stdenv.mkDerivation {
    pname = "spectra-mail-html";
    version = (lib.importTOML ../crates/mail-service/Cargo.toml).package.version;
    src = lib.fileset.toSource {
        root = ../plugin;
        fileset = ../plugin;
    };
    nativeBuildInputs = [cmake ninja];
    buildInputs = [qt6.qtbase qt6.qtdeclarative litehtml gumbo];
    dontWrapQtApps = true;
    cmakeFlags = ["-DQML_DIR=lib/qt-6/qml"];
    passthru.qmlPath = "lib/qt-6/qml";
    meta = {
        description = "Spectra Mail's HTML view: litehtml drawn on QPainter, as a QML module";
        license = lib.licenses.gpl3Only;
    };
}
