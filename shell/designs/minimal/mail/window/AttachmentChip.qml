import QtQuick
import QtQuick.Dialogs
import QtCore
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// One attachment of a mail: a thumbnail for pictures (else a file
// glyph), the name and size; a click opens it (a picture in the
// window's preview, another file with the desktop's app), the arrow saves
// it where a file dialog says.
//   messageId; part (its index); attachment ({name, mime, size})
Rectangle {
    id: root

    property string messageId: ""
    property int part: 0
    property var attachment: ({})
    readonly property bool image: MailFiles.isImage(attachment)
    property string thumb: ""

    width: row.width + Look.space.sm + Look.space.xs
    height: Look.control.lg
    radius: Look.radiusSmall
    color: mouse.containsMouse ? Look.surfaceColor("highest") : Look.surfaceColor("high")
    Accessible.role: Accessible.Button
    Accessible.name: attachment.name ?? ""

    // A picture's thumbnail: fetched once the chip shows.
    Component.onCompleted: if (image)
        MailFiles.fetch(messageId, index, p => root.thumb = p)

    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: MailFiles.open(root.messageId, root.part, root.attachment)
    }

    Row {
        id: row
        x: Look.space.xs
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.sm

        Rectangle {
            width: Look.control.md
            height: Look.control.md
            radius: Look.radiusSmall - Look.space.xs
            clip: true
            color: Theme.surfaceContainerHighest
            Image {
                visible: root.thumb !== ""
                anchors.fill: parent
                source: root.thumb !== "" ? "file://" + encodeURI(root.thumb) : ""
                fillMode: Image.PreserveAspectCrop
                sourceSize.width: Look.control.md * 2
                asynchronous: true
            }
            Icon {
                visible: root.thumb === ""
                anchors.centerIn: parent
                name: root.image ? "image" : (root.attachment.mime ?? "").includes("pdf") ? "picture_as_pdf" : "draft"
                size: Look.icon.md
                color: Theme.onSurfaceVariant
            }
        }
        Column {
            anchors.verticalCenter: parent.verticalCenter
            Label {
                width: Math.min(implicitWidth, 220)
                elide: Text.ElideMiddle
                text: root.attachment.name ?? ""
            }
            Label {
                role: "bodySmall"
                color: Theme.outline
                text: Math.max(1, Math.round((root.attachment.size ?? 0) / 1024)) + " KB"
            }
        }
        IconButton {
            anchors.verticalCenter: parent.verticalCenter
            size: "sm"
            kind: "plain"
            icon: "download"
            accessibleName: "Save " + (root.attachment.name ?? "")
            onClicked: MailFiles.pick("save", dialog.title, root.attachment.name ?? "attachment", dialog.currentFolder, paths => MailFiles.save(root.messageId, root.part, paths[0]), () => dialog.open())
        }
    }

    FileDialog {
        id: dialog
        // Without a portal chooser: Qt's own (the native GTK one aborts
        // without GSettings schemas).
        options: FileDialog.DontUseNativeDialog
        title: "Save attachment"
        fileMode: FileDialog.SaveFile
        currentFolder: StandardPaths.writableLocation(StandardPaths.DownloadLocation)
        selectedFile: currentFolder + "/" + encodeURIComponent(root.attachment.name ?? "attachment")
        onAccepted: MailFiles.save(root.messageId, root.part, selectedFile)
    }
}
