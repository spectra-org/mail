import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// The last Add to contacts (M19 CA1), 8 s: "Added Elena Rossi to Contacts ·
// Undo · Edit in Contacts"; or why it failed.
Rectangle {
    id: root

    visible: MailPeople.added !== null || MailPeople.error !== ""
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
            text: MailPeople.added?.text ?? ("Not added: " + MailPeople.error)
        }
        Button {
            visible: MailPeople.added !== null
            anchors.verticalCenter: parent.verticalCenter
            size: "sm"
            kind: "tonal"
            text: "Undo"
            onClicked: MailPeople.undo()
        }
        Button {
            visible: MailPeople.added !== null
            anchors.verticalCenter: parent.verticalCenter
            size: "sm"
            kind: "tonal"
            text: "Edit in Contacts"
            onClicked: {
                const id = MailPeople.added.id;
                MailPeople.added = null;
                MailPeople.openInContacts(id);
            }
        }
    }
}
