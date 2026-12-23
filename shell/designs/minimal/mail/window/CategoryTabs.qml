pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// The inbox's categories as tabs over the list (M16 CT1a): Primary first,
// the others with their unread count; in a narrow list only the picked
// tab keeps its name. Only in an inbox, not in a search.
Item {
    id: root

    readonly property bool wide: width >= 560

    visible: Mail.categoriesOn && Mail.categories.length > 0
    implicitHeight: visible ? Look.control.md : 0

    Rectangle {
        anchors.bottom: parent.bottom
        width: parent.width
        height: Look.stroke.hairline
        color: Theme.outlineVariant
    }

    Row {
        height: parent.height
        spacing: Look.space.xs

        Repeater {
            model: Mail.categories
            Item {
                id: tab
                required property var modelData
                readonly property bool on: Mail.category === modelData.id
                readonly property bool named: on || root.wide
                width: inner.width + 2 * Look.space.md
                height: parent.height
                Accessible.role: Accessible.PageTab
                Accessible.name: modelData.name + (modelData.unread > 0 ? ", " + modelData.unread + " unread" : "")

                Row {
                    id: inner
                    anchors.centerIn: parent
                    spacing: Look.space.xs
                    Icon {
                        anchors.verticalCenter: parent.verticalCenter
                        name: tab.modelData.icon
                        size: Look.icon.sm
                        filled: tab.on
                        color: tab.on ? Theme.primary : Theme.onSurfaceVariant
                    }
                    Label {
                        visible: tab.named
                        anchors.verticalCenter: parent.verticalCenter
                        role: "label"
                        color: tab.on ? Theme.primary : Theme.onSurfaceVariant
                        text: tab.modelData.name
                    }
                    // Unread elsewhere than Primary: the guard against mail
                    // hidden in a tab you don't look at.
                    Rectangle {
                        visible: tab.modelData.id !== "primary" && tab.modelData.unread > 0
                        anchors.verticalCenter: parent.verticalCenter
                        width: Math.max(height, n.implicitWidth + Look.space.sm)
                        height: Look.type.caption.size + Look.space.xs
                        radius: Look.radiusFull
                        color: Theme.primary
                        Label {
                            id: n
                            anchors.centerIn: parent
                            role: "caption"
                            tabular: true
                            color: Theme.onPrimary
                            text: tab.modelData.unread
                        }
                    }
                }
                Rectangle {
                    visible: tab.on
                    anchors.bottom: parent.bottom
                    width: parent.width
                    height: Look.stroke.ring
                    radius: height / 2
                    color: Theme.primary
                }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: Mail.setCategory(tab.modelData.id)
                }
            }
        }
    }
}
