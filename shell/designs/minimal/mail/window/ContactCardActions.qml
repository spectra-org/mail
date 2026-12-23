import QtQuick
import QtQuick.Layouts
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// The card's actions (M19): a contact's Write, Copy, Mail from and Open in
// Contacts; a stranger's Add to contacts and Add to existing first; without
// Contacts (or one too old) Write, Copy and Mail from only.
//   known
ColumnLayout {
    id: root

    property bool known: false
    readonly property bool adding: !known && MailPeople.offered

    spacing: Look.space.sm

    Button {
        visible: root.adding
        Layout.fillWidth: true
        size: "sm"
        icon: "person_add"
        text: "Add to contacts"
        onClicked: MailPeople.add()
    }
    Flow {
        Layout.fillWidth: true
        spacing: Look.space.sm
        Button {
            visible: root.adding
            size: "sm"
            kind: "tonal"
            text: "Add to existing…"
            onClicked: MailPeople.mode = "existing"
        }
        Button {
            size: "sm"
            kind: root.adding ? "tonal" : "filled"
            icon: "edit"
            text: "Write"
            onClicked: MailPeople.write(MailPeople.address)
        }
        Button {
            size: "sm"
            kind: "tonal"
            icon: "content_copy"
            text: "Copy"
            onClicked: MailPeople.copy(MailPeople.address)
        }
        Button {
            size: "sm"
            kind: "tonal"
            icon: "search"
            text: "Mail from"
            onClicked: MailPeople.mailFrom()
        }
    }
    Label {
        visible: root.known && MailPeople.offered
        Layout.alignment: Qt.AlignHCenter
        Layout.topMargin: Look.space.xs
        role: "bodyStrong"
        color: Theme.primary
        text: "Open in Contacts"
        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            onClicked: MailPeople.openInContacts(MailPeople.person.id)
        }
    }
}
