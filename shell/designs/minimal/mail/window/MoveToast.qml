import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// The last move and its undo (M10 DD2): "Moved 2 conversations to
// Receipts · Undo z", for as long as the service holds the move.
Rectangle {
    id: root

    visible: MailMove.toast !== ""
    width: row.width + Look.space.md + Look.space.xs
    height: Look.control.md
    radius: Look.radiusSmall
    color: Look.surfaceColor("highest")

    Row {
        id: row
        x: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.md
        Label {
            anchors.verticalCenter: parent.verticalCenter
            text: MailMove.toast
        }
        Button {
            visible: MailMove.undoable
            anchors.verticalCenter: parent.verticalCenter
            size: "sm"
            kind: "tonal"
            text: "Undo (z)"
            onClicked: MailMove.undo()
        }
    }
}
