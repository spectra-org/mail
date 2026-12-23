pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."
import "../../../../modules/mail/keys.js" as MailKeys

// A row's quick actions (M20 RA1), over its date and marks: read or
// unread, trash, archive, star. Each runs what its key runs, on this row
// only; a press here never opens, selects or drags the row. On the row's
// own colour (`selected`: its tint), faded in from the left.
//   row; selected; radius (the row's, for the right corners)
Item {
    id: root
    objectName: "rowActions"

    property var row: ({})
    property bool selected: false
    property real radius: 0
    readonly property color base: selected ? Theme.secondaryContainer : Qt.tint(Look.surfaceColor("normal"), Qt.alpha(Theme.onSurface, Look.stateLayer.hover))
    readonly property var keys: Mail.state.keys
    readonly property var actions: [
        {
            name: "read",
            icon: row.unread ? "mail" : "mark_email_unread",
            filled: false,
            tip: MailKeys.tip(row.unread ? "Mark read" : "Mark unread", "unread", keys),
            act: () => Mail.toggleRead(row)
        },
        {
            name: "trash",
            icon: "delete",
            filled: false,
            tip: MailKeys.tip("Move to trash", "trash", keys),
            act: () => Mail.moveRow(row, "trash")
        },
        {
            name: "archive",
            icon: "archive",
            filled: false,
            tip: MailKeys.tip("Archive", "archive", keys),
            act: () => Mail.moveRow(row, "archive")
        },
        {
            name: "star",
            icon: "star",
            filled: !!row.flagged,
            tip: MailKeys.tip(row.flagged ? "Unstar" : "Star", "star", keys),
            act: () => Mail.toggleStar(row)
        }
    ]

    width: fade.width + buttons.width + Look.space.sm

    Rectangle {
        id: fade
        width: Look.space.lg
        height: parent.height
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop {
                position: 0
                color: Qt.alpha(root.base, 0)
            }
            GradientStop {
                position: 1
                color: root.base
            }
        }
    }
    Rectangle {
        anchors.left: fade.right
        anchors.right: parent.right
        height: parent.height
        radius: root.radius
        color: root.base
        // Square on the left, where the fade meets it.
        Rectangle {
            width: root.radius
            height: parent.height
            color: root.base
        }
    }
    Row {
        id: buttons
        x: fade.width
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.xs
        // A count: a mark (a new row) updates the buttons, it doesn't
        // build them again under the pointer.
        Repeater {
            model: root.actions.length
            IconButton {
                id: b
                required property int index
                readonly property var modelData: root.actions[index]
                objectName: "rowAction-" + modelData.name
                size: "sm"
                kind: "plain"
                icon: modelData.icon
                iconFilled: modelData.filled
                contentColor: modelData.filled ? Theme.yellow : root.selected ? Theme.onSecondaryContainer : Theme.onSurfaceVariant
                accessibleName: modelData.tip
                onClicked: modelData.act()
                Tip {
                    text: b.modelData.tip
                }
            }
        }
    }
}
