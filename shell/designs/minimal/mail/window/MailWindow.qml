import Quickshell
import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import ".."

// The Mail window (MW1, decision M8): AppWindow titled "Mail" (class
// spectra-mail, the app's own app id), MailView inside. Esc that nothing
// in it took closes it.
//   screen: the screen it opens on (sizes it)
AppWindow {
    id: win

    title: "Mail"
    mode: MailApp.windowMode
    decorations: MailApp.decorations
    memory: Paths.stateDir + "/mail/window.json"
    preferred: Qt.size(Math.round(Math.min(MailLook.floatSize.width, (screen?.width ?? MailLook.floatSize.width) * MailLook.floatShare)), Math.round(Math.min(MailLook.floatSize.height, (screen?.height ?? MailLook.floatSize.height) * MailLook.floatShare)))
    minimum: MailLook.windowMin
    onCloseRequested: MailApp.close()

    Connections {
        target: MailApp
        function onWindowRaise() {
            win.hypr.raise();
        }
        function onWindowToggle() {
            if (win.hypr.focused)
                MailApp.close();
            else
                win.hypr.raise();
        }
    }

    MailView {
        anchors.fill: parent
        focus: true
    }
}
