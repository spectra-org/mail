pragma Singleton
pragma ComponentBehavior: Bound

import Quickshell.Io
import QtQuick
import "../windows"

// The Mail window: its own Quickshell process (`qs -p shell/mail-app.qml`,
// AppLink); AppWindowState does open/close/toggle. IPC target `mailapp`
// (also `quit`, `compose`). Closing hides it (the process stays,
// reopening is instant).
AppWindowState {
    id: root

    name: "mail"
    shortcut: "mail"
    description: "Toggle the Mail window"
    // `[window] decorations` (the other keys there are the view's).
    conf: Mail.state.window ?? ({})

    signal composeAsked

    IpcHandler {
        target: root.ipcTarget

        function toggle(): void {
            root.toggle();
        }
        function open(): void {
            root.open();
        }
        function close(): void {
            root.close();
        }
        function quit(): void {
            root.quit();
        }
        function compose(): void {
            root.open();
            root.composeAsked();
        }
    }
}
