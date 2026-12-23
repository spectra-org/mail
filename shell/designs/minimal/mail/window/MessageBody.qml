import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// A mail's body (M9, M14): the service's painted HTML as Qt rich text,
// else the plain text. A mail with its own design is drawn on its paper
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

    // Pictures wider than the pane shrink to it (Qt reads no percentage
    // widths on images). The mail's fixed column (`data-column`, from
    // the service) is padded to its width, centred: Qt keeps a table width
    // only on a top-level table and reads no max-width.
    function fit(h: string, w: int): string {
        return h.replace(/<img([^>]*?) width="([\d.]+)"(?: height="([\d.]+)")?/g, (all, rest, iw, ih) => {
            if (Number(iw) <= w || w <= 0)
                return all;
            const s = w / Number(iw);
            return "<img" + rest + " width=\"" + Math.floor(w) + "\"" + (ih ? " height=\"" + Math.floor(Number(ih) * s) + "\"" : "");
        }).replace(/<td data-column="([\d.]+)" data-side="(\w+)"/g, (all, cw, side) => {
            const pad = Math.max(0, Math.floor(w - Number(cw)));
            const left = side === "both" ? Math.floor(pad / 2) : 0;
            return "<td style=\"padding-left: " + left + "px; padding-right: " + (pad - left) + "px\"";
        });
    }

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
        height: text.height + 2 * pad
        readonly property int pad: root.paper ? Look.space.lg : 0
        radius: Look.radiusNormal
        color: root.paper ? root.body.paper : "transparent"

        TextEdit {
            id: text
            x: parent.pad
            y: parent.pad
            width: parent.width - 2 * parent.pad
            readOnly: true
            selectByMouse: true
            textFormat: root.html ? TextEdit.RichText : TextEdit.PlainText
            wrapMode: TextEdit.Wrap
            font.family: Look.fontFamily
            font.pixelSize: Look.type.body.size
            color: root.html && root.body.ink ? root.body.ink : Theme.onSurface
            selectionColor: Theme.primaryContainer
            selectedTextColor: Theme.onPrimaryContainer
            text: root.body === null ? "" : root.body.missing ? "Not fetched yet: offline." : root.html ? root.fit(root.body.html, width) : root.body.text
            onLinkActivated: link => AppScope.openUrl(link)

            HoverHandler {
                enabled: parent.hoveredLink !== ""
                cursorShape: Qt.PointingHandCursor
            }
        }
    }
}
