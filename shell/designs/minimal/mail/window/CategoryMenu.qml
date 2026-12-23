pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// The conversation's category chip's menu (M24 CT2a): the shown tabs,
// the current one checked; a press moves the conversation there (its
// received mail, held with Undo). Esc closes it.
Surface {
    id: root

    readonly property string current: Mail.current?.category ?? ""

    level: "high"
    floating: true
    radius: Look.radiusLarge
    width: 220
    height: col.height + 2 * Look.space.sm
    visible: MailCategories.menu && Mail.current !== null
    focus: visible
    Keys.onEscapePressed: MailCategories.menu = false

    Column {
        id: col
        x: Look.space.sm
        y: Look.space.sm
        width: root.width - 2 * Look.space.sm
        spacing: 2

        Repeater {
            model: MailCategories.tabs
            ListRow {
                id: row
                required property string modelData
                readonly property bool on: root.current === modelData
                width: col.width
                height: Look.control.md
                radius: Look.radiusSmall
                lit: on
                Accessible.name: MailCategories.name(modelData)
                onClicked: {
                    MailCategories.menu = false;
                    if (!row.on)
                        MailCategories.move([Mail.current.id], row.modelData);
                }

                Icon {
                    id: ic
                    x: Look.space.sm
                    anchors.verticalCenter: parent.verticalCenter
                    name: MailCategories.icon(row.modelData)
                    size: Look.icon.md
                    color: row.on ? Theme.primary : Theme.onSurfaceVariant
                }
                Label {
                    anchors.left: ic.right
                    anchors.leftMargin: Look.space.sm
                    anchors.verticalCenter: parent.verticalCenter
                    text: MailCategories.name(row.modelData)
                }
                Icon {
                    visible: row.on
                    anchors.right: parent.right
                    anchors.rightMargin: Look.space.sm
                    anchors.verticalCenter: parent.verticalCenter
                    name: "check"
                    size: Look.icon.md
                    color: Theme.primary
                }
            }
        }
    }
}
