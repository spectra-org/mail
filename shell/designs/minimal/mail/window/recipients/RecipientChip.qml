import QtQuick
import "../../../../../core"
import "../../../../../modules/mail"
import "../../.."
import "../../../blocks"
import "../.."
import ".."

// One recipient in an address field (M22 RC1): a 32 px chip, a 24 px
// avatar and the name. A contact: its photo or initials and its name; a
// stranger (Contacts answered, not a contact): a dashed outline and the
// address; an invalid address: the error colour and mark; without an
// answer the header name or the address on initials. Selected: the ring
// and the x (also on hover). Sharing: a grey disc and a bar.
//   entry ({ raw, name, address, valid }), who (contact ref, null a
//   stranger, undefined not answered), selected; removed(), picked(),
//   edit() (double-click)
Item {
    id: root

    property var entry: ({})
    property var who: undefined
    property bool selected: false
    readonly property bool sharing: Mail.sharing
    readonly property string kind: !entry.valid ? "invalid" : who ? "contact" : who === null && MailPeople.offered ? "stranger" : "plain"
    readonly property string shown: kind === "contact" ? (who.name || entry.name || entry.address) : kind === "plain" ? (entry.name || entry.address) : kind === "stranger" ? entry.address : entry.raw
    readonly property bool hovered: mouse.containsMouse || close.hovered
    readonly property bool showX: (selected || hovered) && !sharing
    signal removed
    signal picked
    signal edit

    implicitWidth: row.implicitWidth + Look.space.xs + (showX ? Look.space.xs : Look.space.md)
    implicitHeight: Look.control.sm
    width: implicitWidth
    height: implicitHeight

    Rectangle {
        anchors.fill: parent
        radius: Look.radiusFull
        color: root.selected ? Theme.primaryContainer : root.kind === "contact" || root.kind === "plain" || root.sharing ? Theme.surfaceContainerHighest : "transparent"
        border.width: root.selected ? Look.stroke.ring : root.kind === "invalid" && !root.sharing ? Look.stroke.hairline : 0
        border.color: root.selected ? Theme.primary : Theme.error
    }
    DashedFrame {
        anchors.fill: parent
        visible: root.kind === "stranger" && !root.selected && !root.sharing
        radius: height / 2
        color: Theme.outline
    }
    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: root.picked()
        onDoubleClicked: root.edit()
    }

    Row {
        id: row
        x: Look.space.xs
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.sm
        Item {
            width: Look.icon.lg
            height: Look.icon.lg
            anchors.verticalCenter: parent.verticalCenter
            Avatar {
                visible: !root.sharing && (root.kind === "contact" || root.kind === "plain")
                anchors.fill: parent
                size: Look.icon.lg
                name: root.shown
                photo: root.kind === "contact" ? (root.who.photo ?? "") : ""
            }
            Rectangle {
                visible: root.sharing || root.kind === "stranger"
                anchors.fill: parent
                radius: Look.radiusFull
                color: Theme.surfaceContainerHigh
                Icon {
                    anchors.centerIn: parent
                    visible: !root.sharing
                    name: "person_add"
                    size: Look.icon.sm
                    color: Theme.outline
                }
            }
            Icon {
                visible: !root.sharing && root.kind === "invalid"
                anchors.centerIn: parent
                name: "error"
                size: Look.icon.lg
                color: Theme.error
            }
        }
        Label {
            visible: !root.sharing
            anchors.verticalCenter: parent.verticalCenter
            role: "bodyStrong"
            color: root.selected ? Theme.onPrimaryContainer : root.kind === "invalid" ? Theme.error : Theme.onSurface
            text: root.shown
        }
        Rectangle {
            visible: root.sharing
            anchors.verticalCenter: parent.verticalCenter
            width: Look.space.xxl * 2 + (root.entry.address?.length ?? 0) % 3 * Look.space.sm
            height: Look.space.sm
            radius: Look.radiusFull
            color: Theme.surfaceContainerHigh
        }
        IconButton {
            id: close
            visible: root.showX
            anchors.verticalCenter: parent.verticalCenter
            size: "sm"
            kind: "plain"
            width: Look.icon.lg
            height: width
            activeFocusOnTab: false
            contentColor: root.selected ? Theme.onPrimaryContainer : Theme.onSurfaceVariant
            iconSize: Look.icon.sm
            icon: "close"
            accessibleName: "Remove " + root.shown
            onClicked: root.removed()
        }
    }
}
