pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// The quick filters over the list (M10 QF1): All, Unread, Starred,
// Files, People, for every account and the search; one at a time.
Row {
    id: root

    spacing: Look.space.xs

    Repeater {
        model: Mail.filters
        Chip {
            id: chip
            required property var modelData
            kind: Mail.filter === modelData.id ? "tonal" : "outline"
            icon: modelData.icon
            text: modelData.name
            Accessible.role: Accessible.Button
            Accessible.name: modelData.name

            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: Mail.setFilter(Mail.filter === chip.modelData.id ? "" : chip.modelData.id)
            }
        }
    }
}
