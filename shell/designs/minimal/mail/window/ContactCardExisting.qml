import QtQuick
import QtQuick.Layouts
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// Add to existing (M19): a search over Contacts' people; a press gives the
// pick this mail's address as one more. Esc goes back to the card.
ColumnLayout {
    id: root

    spacing: Look.space.sm

    onVisibleChanged: {
        if (visible) {
            field.text = MailPeople.headerName.split(" ")[0] ?? "";
            field.forceActiveFocus();
        }
    }

    Label {
        Layout.fillWidth: true
        role: "bodyStrong"
        elide: Text.ElideMiddle
        text: "Add " + MailPeople.address + " to…"
    }
    Field {
        id: field
        Layout.fillWidth: true
        icon: "search"
        placeholder: "A contact"
        fill: Theme.surfaceContainerHighest
        onTextChanged: MailPeople.find(text)
        onKeyPressed: e => {
            if (e.key === Qt.Key_Escape) {
                MailPeople.mode = "card";
                e.accepted = true;
            }
        }
        onAccepted: {
            if (MailPeople.found.length > 0)
                MailPeople.addTo(MailPeople.found[0]);
        }
    }
    Repeater {
        model: MailPeople.found
        ListRow {
            id: hit
            required property var modelData
            Layout.fillWidth: true
            Layout.preferredHeight: Look.control.lg
            radius: Look.radiusSmall
            onClicked: MailPeople.addTo(modelData)

            Avatar {
                id: av
                x: Look.space.sm
                anchors.verticalCenter: parent.verticalCenter
                size: MailLook.avatarSmall
                name: hit.modelData.name
            }
            Column {
                anchors.left: av.right
                anchors.leftMargin: Look.space.md
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                Label {
                    width: parent.width
                    elide: Text.ElideRight
                    text: hit.modelData.name
                }
                Label {
                    width: parent.width
                    role: "bodySmall"
                    color: Theme.outline
                    elide: Text.ElideRight
                    text: hit.modelData.address
                }
            }
        }
    }
    Label {
        visible: field.text.trim() !== "" && MailPeople.found.length === 0
        Layout.fillWidth: true
        role: "bodySmall"
        color: Theme.outline
        text: "No contact found"
    }
    Button {
        Layout.alignment: Qt.AlignRight
        size: "sm"
        kind: "tonal"
        text: "Cancel"
        onClicked: MailPeople.mode = "card"
    }
}
