pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// The label picker over the conversation (M16 LB1a, `l`): the account's
// labels, checked when on, a click turns one on or off; typing filters;
// Esc or a click elsewhere closes it.
//   account; on (the conversation's label ids)
Surface {
    id: root

    property string account: ""
    property var on: []
    readonly property var labels: MailLabels.of(account).filter(b => b.name.toLowerCase().indexOf(filter.text.toLowerCase()) >= 0)

    level: "high"
    floating: true
    radius: Look.radiusLarge
    width: 260
    height: col.height + 2 * Look.space.sm
    visible: MailLabels.picking
    onVisibleChanged: if (visible) {
        filter.text = "";
        filter.input.forceActiveFocus();
    }

    Column {
        id: col
        x: Look.space.sm
        y: Look.space.sm
        width: root.width - 2 * Look.space.sm
        spacing: 2

        Field {
            id: filter
            width: parent.width
            icon: "search"
            placeholder: "Filter labels"
            onKeyPressed: e => {
                if (e.key === Qt.Key_Escape) {
                    MailLabels.picking = false;
                    e.accepted = true;
                } else if ((e.key === Qt.Key_Return || e.key === Qt.Key_Enter) && root.labels.length > 0) {
                    const l = root.labels[0];
                    MailLabels.set(l.id, root.on.indexOf(l.id) < 0);
                    e.accepted = true;
                }
            }
        }
        Repeater {
            model: root.labels
            ListRow {
                id: item
                required property var modelData
                readonly property bool checked: root.on.indexOf(modelData.id) >= 0
                width: col.width
                height: Look.control.md
                radius: Look.radiusSmall
                Accessible.name: modelData.name + (checked ? ", on" : "")
                onClicked: MailLabels.set(modelData.id, !checked)

                Row {
                    x: Look.space.sm
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: Look.space.sm
                    Icon {
                        anchors.verticalCenter: parent.verticalCenter
                        name: item.checked ? "check_box" : "check_box_outline_blank"
                        size: Look.icon.md
                        filled: item.checked
                        color: item.checked ? Theme.primary : Theme.outline
                    }
                    Rectangle {
                        anchors.verticalCenter: parent.verticalCenter
                        width: MailLook.dot
                        height: width
                        radius: Look.radiusFull
                        color: MailLook.folderColor(item.modelData.name)
                    }
                    Label {
                        anchors.verticalCenter: parent.verticalCenter
                        text: item.modelData.name
                    }
                }
            }
        }
        Label {
            visible: root.labels.length === 0
            leftPadding: Look.space.sm
            topPadding: Look.space.sm
            bottomPadding: Look.space.sm
            color: Theme.outline
            text: "No labels"
        }
    }
}
