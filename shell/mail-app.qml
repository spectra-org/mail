//@ pragma UseQApplication
// The Mail window: `qs -p shell/mail-app.qml` (`spectra-mail app open`).
// Its own Quickshell process: a shell restart or crash never closes it, and
// it needs no Spectra: it talks to the mail service and starts it when none
// answers. The shared kit comes from the QML kit (spectra-org/kit/qml)
// through the links in this directory. The app id is the Hyprland class
// (matches spectra-mail.desktop); SPECTRA_MAIL_APP tells the module it is
// the app.
//@ pragma Env QT_QPA_PLATFORMTHEME=gtk3
//@ pragma Env SPECTRA_MAIL_APP=1
//@ pragma AppId spectra-mail
//@ pragma ShellId spectra-mail
import Quickshell
import QtQuick

ShellRoot {
    LazyLoader {
        active: true
        source: "designs/" + (Quickshell.env("SPECTRA_DESIGN") || "minimal") + "/MailAppMain.qml"
    }
}
