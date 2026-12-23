import QtQuick
import QtQuick.Layouts
import "../../../../core"
import "../.."
import "../../blocks"
import ".."

// The card's addresses (M19 CC1): a contact's every address with its kind,
// the one this mail came from (or went to) marked; a stranger's one.
//   person (the service's), address (this mail's)
ColumnLayout {
    id: root

    property var person: ({})
    property string address: ""
    readonly property var rows: person.known ? (person.emails ?? []) : [
        {
            value: address,
            kinds: []
        }
    ]

    spacing: 2

    Repeater {
        model: root.rows
        Rectangle {
            id: r
            required property var modelData
            readonly property bool mine: modelData.value.toLowerCase() === root.address
            Layout.fillWidth: true
            Layout.preferredHeight: Look.control.md
            radius: Look.radiusSmall
            color: mine ? Theme.secondaryContainer : "transparent"

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: Look.space.md
                anchors.rightMargin: Look.space.md
                spacing: Look.space.md
                Label {
                    visible: (r.modelData.kinds ?? []).length > 0
                    Layout.preferredWidth: 40
                    role: "caption"
                    color: Theme.outline
                    elide: Text.ElideRight
                    text: (r.modelData.kinds ?? [])[0] ?? ""
                }
                Label {
                    Layout.fillWidth: true
                    color: r.mine ? Theme.onSecondaryContainer : Theme.onSurface
                    elide: Text.ElideMiddle
                    text: r.modelData.value
                }
                Label {
                    visible: r.mine
                    role: "label"
                    color: Theme.primary
                    text: "this mail"
                }
            }
        }
    }
}
