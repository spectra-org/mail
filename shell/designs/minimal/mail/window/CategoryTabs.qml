pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// Proton's categories as tabs over the inbox (M24 CT2a): Primary first,
// the shown ones in Proton's order, the open one underlined; a dot for
// unread (`[categories] counts`: the number). A dragged row drops on a
// tab (DD2's outline); the open tab and tabs that can't take the rows
// (mail of an account without categories) dim while dragging.
Item {
    id: root

    // Every dragged row's account has categories.
    readonly property bool takes: MailMove.dragging && Mail.rows.filter(r => MailMove.dragIds.indexOf(r.id) >= 0).every(r => MailCategories.of(r.account))

    visible: MailCategories.active
    height: visible ? Look.control.sm + Look.space.xs : 0

    Rectangle {
        anchors.bottom: parent.bottom
        width: parent.width
        height: 1
        color: Theme.outlineVariant
    }

    Row {
        id: tabs
        height: parent.height
        spacing: 2

        Repeater {
            model: MailCategories.tabs
            Item {
                id: tab
                required property string modelData
                readonly property bool open: MailCategories.tab === modelData
                readonly property bool ok: root.takes && !open
                readonly property int unread: MailCategories.unread[modelData] ?? 0
                objectName: "tab:" + modelData
                width: body.width + 2 * Look.space.md
                height: tabs.height
                opacity: MailMove.dragging && !ok ? 0.35 : 1
                Accessible.role: Accessible.PageTab
                Accessible.name: MailCategories.name(modelData) + (unread > 0 ? ", " + unread + " unread" : "")

                Row {
                    id: body
                    anchors.centerIn: parent
                    spacing: Look.space.xs
                    Label {
                        anchors.verticalCenter: parent.verticalCenter
                        role: "label"
                        color: tab.open ? Theme.primary : Theme.onSurfaceVariant
                        text: MailCategories.name(tab.modelData)
                    }
                    Rectangle {
                        visible: tab.unread > 0 && !MailCategories.counts
                        anchors.verticalCenter: parent.verticalCenter
                        width: MailLook.dot
                        height: width
                        radius: Look.radiusFull
                        color: Theme.primary
                    }
                    Rectangle {
                        visible: tab.unread > 0 && MailCategories.counts
                        anchors.verticalCenter: parent.verticalCenter
                        width: Math.max(height, n.width + Look.space.sm)
                        height: n.height
                        radius: Look.radiusFull
                        color: Theme.primary
                        Label {
                            id: n
                            anchors.centerIn: parent
                            role: "caption"
                            tabular: true
                            color: Theme.onPrimary
                            text: tab.unread
                        }
                    }
                }
                Rectangle {
                    visible: tab.open
                    anchors.bottom: parent.bottom
                    width: parent.width
                    height: 2
                    color: Theme.primary
                }
                // DD2's drop outline.
                Rectangle {
                    anchors.fill: parent
                    radius: Look.radiusSmall
                    color: "transparent"
                    border.width: 2
                    border.color: Theme.primary
                    visible: tab.ok && MailMove.over === "category:" + tab.modelData
                }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: MailCategories.pick(tab.modelData)
                }
                DropArea {
                    anchors.fill: parent
                    keys: ["mail"]
                    onEntered: if (tab.ok) {
                        MailMove.over = "category:" + tab.modelData;
                        MailMove.overName = MailCategories.name(tab.modelData);
                    }
                    onExited: if (MailMove.over === "category:" + tab.modelData)
                        MailMove.over = ""
                }
            }
        }
    }
}
