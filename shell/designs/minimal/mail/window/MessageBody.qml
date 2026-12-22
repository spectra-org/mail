import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// A mail's body (M9): the service's sanitised HTML (remote content held
// back unless allowed, colours adapted to the theme) as Qt rich text, else
// the plain text. Links open only on a click. Above it: what was held
// back, and the look (adapted or original, `O`), each per sender.
//   message (a `thread` message with its body)
Column {
    id: root

    property var message: ({})
    readonly property var body: message.body ?? null
    readonly property bool html: (body?.html ?? "") !== ""
    readonly property string sender: message.from_addr ?? ""

    spacing: Look.space.sm

    Rectangle {
        visible: (root.body?.blocked ?? 0) > 0 && !(root.body?.allowed ?? false)
        width: root.width
        height: Look.control.md
        radius: Look.radiusSmall
        color: Theme.surfaceContainerHigh

        Icon {
            id: shield
            x: Look.space.md
            anchors.verticalCenter: parent.verticalCenter
            name: "hide_image"
            color: Theme.onSurfaceVariant
        }
        Label {
            anchors.left: shield.right
            anchors.leftMargin: Look.space.sm
            anchors.right: allow.left
            anchors.verticalCenter: parent.verticalCenter
            role: "bodySmall"
            color: Theme.onSurfaceVariant
            elide: Text.ElideRight
            text: "Remote content held back (" + (root.body?.blocked ?? 0) + "): it can tell the sender you read this."
        }
        Button {
            id: allow
            anchors.right: parent.right
            anchors.rightMargin: Look.space.xs
            anchors.verticalCenter: parent.verticalCenter
            size: "sm"
            kind: "tonal"
            text: "Always from this sender"
            onClicked: Mail.allowRemote(root.sender, true)
        }
    }

    Row {
        visible: root.html
        spacing: Look.space.sm
        Chip {
            kind: "outline"
            icon: root.body?.look === "original" ? "contrast" : "palette"
            text: root.body?.look === "original" ? "As sent" : "Adapted to the theme"
        }
        Button {
            size: "sm"
            kind: "tonal"
            text: root.body?.look === "original" ? "Adapt (O)" : "Show original (O)"
            onClicked: Mail.original(root.sender, root.body?.look !== "original")
        }
    }

    TextEdit {
        width: root.width
        readOnly: true
        selectByMouse: true
        textFormat: root.html ? TextEdit.RichText : TextEdit.PlainText
        wrapMode: TextEdit.Wrap
        font.family: Look.fontFamily
        font.pixelSize: Look.type.body.size
        color: Theme.onSurface
        selectionColor: Theme.primaryContainer
        text: root.body === null ? "" : root.body.missing ? "Not fetched yet: offline." : root.html ? root.body.html : root.body.text
        onLinkActivated: link => Qt.openUrlExternally(link)

        HoverHandler {
            enabled: parent.hoveredLink !== ""
            cursorShape: Qt.PointingHandCursor
        }
    }
}
