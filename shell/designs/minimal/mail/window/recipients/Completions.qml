pragma ComponentBehavior: Bound

import QtQuick
import "../../../../../core"
import "../../../../../modules/mail"
import "../../.."
import "../../../blocks"
import "../.."
import ".."

// The completion popup under an address field, as rows show people
// (M19): the contact's photo (else initials), the name over the address;
// a group by its icon and its count. `pick` is the highlighted row.
//   found, pick; taken(index)
Rectangle {
    id: root

    property var found: []
    property int pick: 0
    signal taken(int index)

    visible: root.found.length > 0 && !Mail.sharing
    height: list.height + 2 * Look.space.xs
    radius: Look.radiusSmall
    color: Look.surfaceColor("highest")
    Column {
        id: list
        x: Look.space.xs
        y: Look.space.xs
        width: parent.width - 2 * Look.space.xs
        Repeater {
            model: root.found
            ListRow {
                id: row
                required property var modelData
                required property int index
                readonly property bool group: modelData.kind === "group"
                readonly property bool known: modelData.kind === "contact"
                width: list.width
                height: Look.control.lg
                radius: Look.radiusSmall
                selected: index === root.pick
                onClicked: root.taken(index)
                // As a row or a header shows a person (M19): the
                // contact's photo (else initials), the name, the address
                // under it; a group by its icon and its count.
                Item {
                    id: who
                    x: Look.space.md
                    anchors.verticalCenter: parent.verticalCenter
                    width: MailLook.avatar
                    height: MailLook.avatar
                    Avatar {
                        anchors.fill: parent
                        visible: !row.group
                        name: row.modelData.name || row.modelData.address
                        photo: row.known ? (row.modelData.photo ?? "") : ""
                    }
                    Rectangle {
                        anchors.fill: parent
                        visible: row.group
                        radius: Look.radiusFull
                        color: Theme.tertiaryContainer
                        Icon {
                            anchors.centerIn: parent
                            name: "group"
                            filled: false
                            color: Theme.onTertiaryContainer
                        }
                    }
                }
                Column {
                    x: who.x + who.width + Look.space.md
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width - x - Look.space.md
                    Label {
                        width: parent.width
                        elide: Text.ElideRight
                        role: "bodyStrong"
                        color: row.fg
                        text: row.group ? row.modelData.name : (row.modelData.name || row.modelData.address)
                    }
                    Label {
                        width: parent.width
                        visible: text !== ""
                        elide: Text.ElideRight
                        role: "bodySmall"
                        color: row.fgVariant
                        text: row.group ? row.modelData.with_email + " of " + row.modelData.members + " with email" : (row.modelData.name ? row.modelData.address : "")
                    }
                }
            }
        }
    }
}
