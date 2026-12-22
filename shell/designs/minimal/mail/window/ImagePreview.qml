import QtQuick
import QtQuick.Dialogs
import QtCore
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// A picture attachment shown big over the window (MailFiles.preview):
// its name, Save, Open with the desktop's app, Close (Esc or a click
// beside it).
Rectangle {
    id: root

    readonly property var p: MailFiles.preview

    visible: p !== null
    color: Qt.alpha(Theme.scrim, 0.7)
    z: 50

    MouseArea {
        anchors.fill: parent
        onClicked: MailFiles.preview = null
    }

    Image {
        anchors.centerIn: parent
        width: Math.min(implicitWidth, root.width - 2 * Look.space.xxl)
        height: Math.min(implicitHeight, root.height - bar.height - 3 * Look.space.xxl)
        fillMode: Image.PreserveAspectFit
        source: root.p ? "file://" + encodeURI(root.p.path) : ""
        asynchronous: true
        MouseArea {
            anchors.fill: parent
        }
    }

    Rectangle {
        id: bar
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Look.space.xl
        width: row.width + 2 * Look.space.sm
        height: Look.control.lg
        radius: Look.radiusNormal
        color: Look.surfaceColor("high")
        Row {
            id: row
            anchors.centerIn: parent
            spacing: Look.space.sm
            Label {
                anchors.verticalCenter: parent.verticalCenter
                leftPadding: Look.space.sm
                rightPadding: Look.space.sm
                text: root.p?.name ?? ""
            }
            Button {
                anchors.verticalCenter: parent.verticalCenter
                kind: "tonal"
                icon: "download"
                text: "Save"
                onClicked: {
                    // The preview may close while the chooser is open.
                    const p = root.p;
                    MailFiles.pick("save", dialog.title, p.name ?? "picture", dialog.currentFolder, paths => MailFiles.save(p.id, p.index, paths[0]), () => dialog.open());
                }
            }
            Button {
                anchors.verticalCenter: parent.verticalCenter
                kind: "tonal"
                icon: "open_in_new"
                text: "Open"
                onClicked: {
                    AppScope.openUrl("file://" + encodeURI(root.p.path));
                    MailFiles.preview = null;
                }
            }
            IconButton {
                anchors.verticalCenter: parent.verticalCenter
                kind: "plain"
                icon: "close"
                accessibleName: "Close (Esc)"
                onClicked: MailFiles.preview = null
            }
        }
    }

    FileDialog {
        id: dialog
        // Without a portal chooser: Qt's own (the native GTK one aborts
        // without GSettings schemas).
        options: FileDialog.DontUseNativeDialog
        title: "Save picture"
        fileMode: FileDialog.SaveFile
        currentFolder: StandardPaths.writableLocation(StandardPaths.DownloadLocation)
        selectedFile: currentFolder + "/" + encodeURIComponent(root.p?.name ?? "picture")
        onAccepted: MailFiles.save(root.p.id, root.p.index, selectedFile)
    }
}
