import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// A mail's body (M9, M14, M15): the service's painted HTML in HtmlView
// (litehtml, HtmlBody), else the plain text. A mail with its own design is drawn on its paper
// (a card, HR1a); a plain one in the theme's colours. Links open only on
// a click. Above it: what was held back (load it this time, or always
// for the sender: RC1a), and the look (`O` switches it).
//   message (a `thread` message with its body)
Column {
    id: root

    property var message: ({})
    readonly property var body: message.body ?? null
    readonly property bool html: (body?.html ?? "") !== ""
    readonly property string sender: message.from_addr ?? ""
    readonly property string look: body?.look ?? ""
    readonly property bool paper: html && (body?.paper ?? "") !== ""
    readonly property bool designed: body?.designed ?? false
    readonly property bool adapted: look === "themed" || look === "adapted"

    spacing: Look.space.sm

    Rectangle {
        visible: (root.body?.blocked ?? 0) > 0 && !(root.body?.allowed ?? false)
        width: root.width
        height: held.height + 2 * Look.space.sm
        radius: Look.radiusSmall
        color: Theme.surfaceContainerHigh

        // The text and the actions side by side while all fit; else the
        // text takes its line and the actions wrap below it.
        Flow {
            id: held
            x: Look.space.md
            y: Look.space.sm
            width: parent.width - 2 * Look.space.md
            spacing: Look.space.sm

            Row {
                readonly property bool oneLine: implicitWidth + once.width + always.width + 2 * held.spacing <= held.width
                spacing: Look.space.sm
                width: oneLine ? implicitWidth : held.width
                Icon {
                    id: shield
                    name: "hide_image"
                    color: Theme.onSurfaceVariant
                }
                Label {
                    width: Math.min(implicitWidth, held.width - shield.width - Look.space.sm)
                    role: "bodySmall"
                    color: Theme.onSurfaceVariant
                    wrapMode: Text.WordWrap
                    text: "Pictures held back (" + (root.body?.blocked ?? 0) + "): loading them can tell the sender you read this."
                }
            }
            Button {
                id: once
                size: "sm"
                text: "Load this time"
                onClicked: Mail.loadRemoteOnce(root.message.id)
            }
            Button {
                id: always
                size: "sm"
                kind: "tonal"
                text: "Always for this sender"
                onClicked: Mail.allowRemote(root.sender, true)
            }
        }
    }

    // The look, and `O` to switch it: a designed mail between as designed
    // (which is as sent) and adapted to the theme; a plain one between
    // themed and as sent.
    Row {
        visible: root.html
        spacing: Look.space.sm
        Chip {
            kind: "outline"
            icon: root.adapted ? "palette" : root.look === "designed" ? "draw" : "contrast"
            text: root.adapted ? "Adapted to the theme" : root.look === "designed" ? "As designed" : "As sent"
        }
        Button {
            size: "sm"
            kind: "tonal"
            text: root.adapted ? (root.designed ? "As designed (O)" : "Show original (O)") : "Adapt to the theme (O)"
            onClicked: Mail.toggleLook(root.message)
        }
    }

    Rectangle {
        width: root.width
        height: (htmlBody.active ? htmlBody.height : text.height) + 2 * pad
        readonly property int pad: root.paper ? Look.space.lg : 0
        radius: Look.radiusNormal
        color: root.paper ? root.body.paper : "transparent"

        // HTML in HtmlView; the plain text (and, should the HtmlView plugin
        // be missing, the mail's plain part) in a TextEdit.
        Loader {
            id: htmlBody
            x: parent.pad
            y: parent.pad
            width: parent.width - 2 * parent.pad
            active: root.html && !root.body.missing && status !== Loader.Error
            source: "HtmlBody.qml"
            onLoaded: item.body = Qt.binding(() => root.body)
        }

        TextEdit {
            id: text
            visible: !htmlBody.active
            x: parent.pad
            y: parent.pad
            width: parent.width - 2 * parent.pad
            readOnly: true
            selectByMouse: true
            textFormat: TextEdit.PlainText
            wrapMode: TextEdit.Wrap
            font.family: Look.fontFamily
            font.pixelSize: Look.type.body.size
            color: root.html && root.body.ink ? root.body.ink : Theme.onSurface
            selectionColor: Theme.primaryContainer
            selectedTextColor: Theme.onPrimaryContainer
            text: visible ? (root.body === null ? "" : root.body.missing ? "Not fetched yet: offline." : root.body.text) : ""
        }
    }
}
