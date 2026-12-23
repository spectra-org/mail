import QtQuick
import "../../../../../core"
import "../../../../../modules/mail"
import "../../.."
import "../../../blocks"
import "../.."
import ".."

// A member of an unfolded group, or one of its switches: a 32 px pill
// with the member's initials (or an outlined glyph: the filled ones of
// the icon font render garbled this small) and the name. Sharing: a grey
// disc and a bar for a member.
//   text, icon ("" the initials), kind ("surface" | "outline"); clicked()
Item {
    id: root

    property string text: ""
    property string icon: ""
    property string kind: "surface"
    readonly property bool hidden: Mail.sharing && icon === ""
    signal clicked

    implicitWidth: row.implicitWidth + Look.space.xs + Look.space.md
    implicitHeight: Look.control.sm

    Rectangle {
        anchors.fill: parent
        radius: Look.radiusFull
        color: root.kind === "outline" ? "transparent" : Look.surfaceColor("high")
        border.width: root.kind === "outline" ? Look.stroke.hairline : 0
        border.color: Theme.outlineVariant
    }
    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        onClicked: root.clicked()
    }
    Row {
        id: row
        x: Look.space.xs
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.sm
        Item {
            anchors.verticalCenter: parent.verticalCenter
            width: Look.icon.lg
            height: Look.icon.lg
            Avatar {
                visible: root.icon === "" && !root.hidden
                anchors.fill: parent
                size: Look.icon.lg
                name: root.text
            }
            Rectangle {
                visible: root.hidden
                anchors.fill: parent
                radius: Look.radiusFull
                color: Theme.surfaceContainerHighest
            }
            Icon {
                visible: root.icon !== ""
                anchors.centerIn: parent
                name: root.icon
                size: Look.icon.md
                color: Theme.onSurfaceVariant
            }
        }
        Label {
            visible: !root.hidden
            anchors.verticalCenter: parent.verticalCenter
            role: "label"
            text: root.text
        }
        Rectangle {
            visible: root.hidden
            anchors.verticalCenter: parent.verticalCenter
            width: Look.space.xxl * 2
            height: Look.space.sm
            radius: Look.radiusFull
            color: Theme.surfaceContainerHighest
        }
    }
}
