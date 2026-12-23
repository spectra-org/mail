import QtQuick
import "../../../../../core"
import "../../../../../modules/mail"
import "../../.."
import "../../../blocks"
import "../.."

// A sidebar entry: a glyph (or a label's or account's dot), the name, a count.
//   icon, tint (the glyph's colour, filled: a folder's), dot (a colour;
//   icon ""), text, count, accent (unread count in primary), selected,
//   indent, trailing (a glyph at the end), note, warn (a word for the count, in red); dropTo, dropAccount,
//   dropName, spring (a drop target for dragged mail; sprung() unfolds);
//   action (a glyph: a button in place of the count while hovered, M24
//   FM1a), actionShown (keep it, its menu is open); clicked(), acted(button)
ListRow {
    id: root

    property string icon: ""
    property color tint: "transparent"
    property color dot: "transparent"
    property string text: ""
    property int count: 0
    property bool accent: false
    property int indent: 0
    property string trailing: ""
    // A word in place of the count ("1 problem"); `warn`: in the error colour.
    property string note: ""
    property bool warn: false
    // A drop target for dragged mail (M10 DD2): a mailbox id and its account;
    // `spring`: a drag resting here a moment fires sprung() (unfold).
    property string dropTo: ""
    property string dropName: text
    property string dropAccount: ""
    property bool spring: false
    property string action: ""
    property bool actionShown: false
    readonly property bool acting: action !== "" && (hovered || act.hovered || actionShown) && !MailMove.dragging
    readonly property bool dropOk: dropTo !== "" && MailMove.dragging && dropAccount === MailMove.dragAccount
    signal sprung
    signal acted(Item button)

    height: Look.control.sm
    radius: Look.radiusSmall
    // Another account's folder can't take the dragged mail: dimmed.
    opacity: MailMove.dragging && dropTo !== "" && !dropOk ? 0.35 : 1
    Accessible.name: text

    Icon {
        id: glyph
        visible: root.icon !== ""
        x: Look.space.sm + root.indent
        anchors.verticalCenter: parent.verticalCenter
        name: root.icon
        size: Look.icon.md
        filled: root.selected || root.tint.a > 0
        color: root.selected ? Theme.primary : root.tint.a > 0 ? root.tint : Theme.onSurfaceVariant
    }
    Rectangle {
        id: disc
        visible: root.icon === ""
        x: Look.space.sm + root.indent + (Look.icon.md - width) / 2
        anchors.verticalCenter: parent.verticalCenter
        width: MailLook.dot
        height: width
        radius: Look.radiusFull
        color: root.dot
    }
    Label {
        anchors.left: parent.left
        anchors.leftMargin: Look.space.sm + root.indent + Look.icon.md + Look.space.md
        anchors.right: n.left
        anchors.rightMargin: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter
        color: root.selected ? Theme.onSurface : Theme.onSurfaceVariant
        elide: Text.ElideRight
        text: root.text
    }
    Label {
        id: n
        anchors.right: act.visible ? act.left : tr.left
        anchors.rightMargin: act.visible || tr.visible ? Look.space.xs : 0
        anchors.verticalCenter: parent.verticalCenter
        role: "label"
        tabular: true
        color: root.warn ? Theme.error : root.accent || root.selected ? Theme.primary : Theme.outline
        visible: !act.visible
        text: root.note !== "" ? root.note : root.count > 0 ? root.count : ""
    }
    IconButton {
        id: act
        visible: root.acting
        anchors.right: tr.left
        anchors.rightMargin: Look.space.xs
        anchors.verticalCenter: parent.verticalCenter
        width: Look.control.sm - Look.space.xs
        height: width
        kind: "tonal"
        icon: root.action
        iconSize: Look.icon.md
        accessibleName: root.action === "more_horiz" ? "More for " + root.text : "New in " + root.text
        onClicked: root.acted(act)
    }
    Icon {
        id: tr
        visible: root.trailing !== ""
        anchors.right: parent.right
        anchors.rightMargin: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter
        width: visible ? Look.icon.md : 0
        name: root.trailing
        size: Look.icon.md
        color: Theme.outline
    }
    // The drop target's outline.
    Rectangle {
        anchors.fill: parent
        radius: root.radius
        color: "transparent"
        border.width: 2
        border.color: Theme.primary
        visible: root.dropOk && MailMove.over === root.dropTo
    }

    DropArea {
        anchors.fill: parent
        keys: ["mail"]
        enabled: root.dropTo !== "" || root.spring
        onEntered: {
            if (root.spring)
                springTimer.start();
            if (root.dropOk) {
                MailMove.over = root.dropTo;
                MailMove.overName = root.dropName;
            }
        }
        onExited: {
            springTimer.stop();
            if (MailMove.over === root.dropTo)
                MailMove.over = "";
        }
    }
    Timer {
        id: springTimer
        interval: 600
        onTriggered: root.sprung()
    }
}
