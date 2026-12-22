import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// A sidebar entry: a glyph (or an account's dot), the name, a count;
// slim (the rail): the glyph only, a dot for unread.
//   icon, dot (a colour; icon ""), text, count, accent (unread count in
//   primary), selected, slim, indent, trailing (a glyph at the end),
//   note, warn (a word for the count, in red); dropTo, dropAccount,
//   dropName, spring (a drop target for dragged mail; sprung() unfolds);
//   clicked()
ListRow {
    id: root

    property string icon: ""
    property color dot: "transparent"
    property string text: ""
    property int count: 0
    property bool accent: false
    property bool slim: false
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
    readonly property bool dropOk: dropTo !== "" && MailMove.dragging && dropAccount === MailMove.dragAccount
    signal sprung

    height: Look.control.sm
    radius: Look.radiusSmall
    // Another account's folder can't take the dragged mail: dimmed.
    opacity: MailMove.dragging && dropTo !== "" && !dropOk ? 0.35 : 1
    Accessible.name: text

    Icon {
        id: glyph
        visible: root.icon !== ""
        x: root.slim ? (root.width - width) / 2 : Look.space.sm + root.indent
        anchors.verticalCenter: parent.verticalCenter
        name: root.icon
        size: Look.icon.md
        filled: root.selected
        color: root.selected ? Theme.primary : Theme.onSurfaceVariant
    }
    Rectangle {
        id: disc
        visible: root.icon === ""
        x: root.slim ? (root.width - width) / 2 : Look.space.sm + root.indent + (Look.icon.md - width) / 2
        anchors.verticalCenter: parent.verticalCenter
        // The rail: a tinted disc with the account's initial.
        width: root.slim ? MailLook.avatarSmall : MailLook.dot
        height: width
        radius: Look.radiusFull
        color: root.slim ? Qt.alpha(root.dot, 0.25) : root.dot
        Label {
            visible: root.slim
            anchors.centerIn: parent
            role: "label"
            color: root.dot
            text: root.text.slice(0, 1).toUpperCase()
        }
    }
    Label {
        visible: !root.slim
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
        visible: !root.slim
        anchors.right: tr.left
        anchors.rightMargin: tr.visible ? Look.space.xs : 0
        anchors.verticalCenter: parent.verticalCenter
        role: "label"
        tabular: true
        color: root.warn ? Theme.error : root.accent || root.selected ? Theme.primary : Theme.outline
        text: root.note !== "" ? root.note : root.count > 0 ? root.count : ""
    }
    Icon {
        id: tr
        visible: !root.slim && root.trailing !== ""
        anchors.right: parent.right
        anchors.rightMargin: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter
        width: visible ? Look.icon.md : 0
        name: root.trailing
        size: Look.icon.md
        color: Theme.outline
    }
    Rectangle {
        visible: root.slim && root.count > 0 && root.accent
        x: (root.icon !== "" ? glyph.x + glyph.width : disc.x + disc.width) - width / 2
        y: root.icon !== "" ? Look.space.xs : 0
        width: MailLook.dot
        height: width
        radius: Look.radiusFull
        color: Theme.primary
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
