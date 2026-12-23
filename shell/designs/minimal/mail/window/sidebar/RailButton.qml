import QtQuick
import "../../../../../core"
import "../../../../../modules/mail"
import "../../.."
import "../../../blocks"
import "../.."
import "tree.js" as Tree

// A place on the rail (RL1a): a 48 × 32 pill, primary when it is the
// current one (a filled glyph), a number badge (grey: a count, not news;
// red: a problem) and a tooltip with its name and count.
//   icon, avatar (a colour: a disc with `text`'s initial in place of the
//   glyph), text, count, muted, warn, tip (the tooltip's second part), tint,
//   selected, overlay (the item the tooltip goes over), clicked()
ListRow {
    id: root

    property string icon: ""
    property color avatar: "transparent"
    property string text: ""
    property int count: 0
    property bool muted: false
    property bool warn: false
    property Item overlay: null
    property string tip: count > 0 ? count + (muted ? "" : " unread") : ""
    // The glyph's colour (a status); unset: by `selected`.
    property color tint: "transparent"

    width: Look.control.lg
    height: Look.control.sm
    radius: Look.radiusFull
    Accessible.name: text

    Icon {
        id: glyph
        visible: root.avatar.a === 0
        anchors.centerIn: parent
        name: root.icon
        size: Look.icon.md
        filled: root.selected
        color: root.tint.a > 0 ? root.tint : root.selected ? Theme.primary : Theme.onSurfaceVariant
    }
    Rectangle {
        id: disc
        visible: root.avatar.a > 0
        anchors.centerIn: parent
        width: MailLook.avatarSmall
        height: width
        radius: Look.radiusFull
        color: root.avatar
        Label {
            anchors.centerIn: parent
            role: "label"
            color: Look.onColour(disc.color)
            text: root.text.slice(0, 1).toUpperCase()
        }
    }
    Rectangle {
        readonly property Item mark: disc.visible ? disc : glyph
        visible: badge.text !== ""
        x: mark.x + mark.width - Look.space.sm
        y: mark.y - Look.space.sm
        width: Math.max(height, badge.implicitWidth + Look.space.sm)
        height: Look.icon.sm
        radius: Look.radiusFull
        color: root.warn ? Theme.error : root.muted ? Theme.surfaceContainerHighest : Theme.primary
        Label {
            id: badge
            anchors.centerIn: parent
            role: "caption"
            font.weight: Look.type.label.weight
            tabular: true
            color: root.warn ? Theme.onError : root.muted ? Theme.onSurface : Theme.onPrimary
            text: root.warn ? "!" : Tree.badge(root.count)
        }
    }

    // The tooltip, over the window's content (beside the rail).
    Rectangle {
        id: tipBox
        readonly property bool on: root.hovered && !MailMove.dragging
        readonly property point at: on ? root.mapToItem(tipBox.parent, root.width + Look.space.sm, root.height / 2) : Qt.point(0, 0)
        parent: root.overlay ?? root
        z: 100
        visible: on
        x: at.x
        y: at.y - height / 2
        width: tipText.implicitWidth + 2 * Look.space.md
        height: Look.control.sm - Look.space.xs
        radius: Look.radiusSmall
        color: Theme.surfaceContainerHigh
        Label {
            id: tipText
            anchors.centerIn: parent
            role: "label"
            textFormat: Text.StyledText
            text: root.text + (root.tip !== "" ? "<font color=\"" + Theme.outline + "\"> · " + root.tip + "</font>" : "")
        }
    }
}
