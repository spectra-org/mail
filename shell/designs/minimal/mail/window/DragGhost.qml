import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// What a mail drag carries, at the pointer (M10 DD2): a pill with the
// count. Its Drag reaches the sidebar's DropAreas.
Rectangle {
    id: root

    readonly property point at: parent ? parent.mapFromItem(null, MailMove.pos.x, MailMove.pos.y) : Qt.point(0, 0)

    visible: MailMove.dragging
    x: at.x + Look.space.md
    y: at.y - height / 2
    z: 100
    width: row.width + 2 * Look.space.md
    height: Look.control.sm
    radius: Look.radiusFull
    color: Theme.primary
    Drag.active: MailMove.dragging
    Drag.keys: ["mail"]
    Drag.hotSpot.x: -Look.space.md
    Drag.hotSpot.y: height / 2

    Row {
        id: row
        anchors.centerIn: parent
        spacing: Look.space.sm
        Icon {
            anchors.verticalCenter: parent.verticalCenter
            name: "mail"
            size: Look.icon.sm
            color: Theme.onPrimary
        }
        Label {
            anchors.verticalCenter: parent.verticalCenter
            role: "label"
            color: Theme.onPrimary
            text: MailMove.dragIds.length === 1 ? "1 conversation" : MailMove.dragIds.length + " conversations"
        }
    }
}
