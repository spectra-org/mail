pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Dialogs
import QtCore
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// The files an outgoing mail carries: a chip per file (x takes it off)
// and Attach (the desktop's file chooser, several at once).
//   files (paths); changed()
Flow {
    id: root

    property var files: []
    signal changed

    function name(p: string): string {
        return p.slice(p.lastIndexOf("/") + 1);
    }

    spacing: Look.space.sm

    Repeater {
        model: root.files
        Rectangle {
            id: chip
            required property string modelData
            required property int index
            height: Look.control.md
            width: row.width + Look.space.md + Look.space.xs
            radius: Look.radiusSmall
            color: Look.surfaceColor("high")
            Row {
                id: row
                x: Look.space.md
                anchors.verticalCenter: parent.verticalCenter
                spacing: Look.space.xs
                Icon {
                    anchors.verticalCenter: parent.verticalCenter
                    name: "attach_file"
                    size: Look.icon.md
                    color: Theme.onSurfaceVariant
                }
                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.min(implicitWidth, 220)
                    elide: Text.ElideMiddle
                    text: root.name(chip.modelData)
                }
                IconButton {
                    anchors.verticalCenter: parent.verticalCenter
                    size: "sm"
                    kind: "plain"
                    icon: "close"
                    accessibleName: "Remove " + root.name(chip.modelData)
                    onClicked: {
                        root.files = root.files.filter((_, i) => i !== chip.index);
                        root.changed();
                    }
                }
            }
        }
    }
    Button {
        kind: "tonal"
        icon: "attach_file"
        text: "Attach"
        onClicked: MailFiles.pick("open", dialog.title, "", dialog.currentFolder, paths => {
            root.files = root.files.concat(paths);
            root.changed();
        }, () => dialog.open())
    }

    FileDialog {
        id: dialog
        title: "Attach files"
        // Without a portal chooser: Qt's own (the native GTK one aborts
        // without GSettings schemas).
        options: FileDialog.DontUseNativeDialog
        fileMode: FileDialog.OpenFiles
        currentFolder: StandardPaths.writableLocation(StandardPaths.HomeLocation)
        onAccepted: {
            root.files = root.files.concat(selectedFiles.map(u => MailFiles.pathOf(u)));
            root.changed();
        }
    }
}
