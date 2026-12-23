import QtQuick
import "../../../../../core"
import "../../.."
import "../../../blocks"
import "../.."

// A sidebar row turned into its own field (M24 FM1a): a new folder or
// label being named, or one renamed in place, its text selected. Enter
// keeps it, Esc or leaving it drops it.
//   icon, dot (a label's colour; icon ""), text (the start), indent,
//   placeholder; done(name), cancelled()
Rectangle {
    id: root

    property string icon: "folder"
    property color dot: "transparent"
    property string text: ""
    property int indent: 0
    property string placeholder: ""
    property bool _over: false

    signal done(string name)
    signal cancelled

    function finish(keep: bool): void {
        if (_over)
            return;
        _over = true;
        if (keep)
            done(input.text);
        else
            cancelled();
    }

    height: Look.control.sm
    radius: Look.radiusSmall
    color: Theme.surface
    border.width: 2
    border.color: Theme.primary
    Component.onCompleted: {
        input.text = text;
        input.selectAll();
        input.forceActiveFocus();
    }

    Icon {
        id: glyph
        visible: root.icon !== ""
        x: Look.space.sm + root.indent
        anchors.verticalCenter: parent.verticalCenter
        name: root.icon
        size: Look.icon.md
        color: Theme.onSurfaceVariant
    }
    Rectangle {
        visible: root.icon === ""
        x: Look.space.sm + root.indent + (Look.icon.md - width) / 2
        anchors.verticalCenter: parent.verticalCenter
        width: MailLook.dot
        height: width
        radius: Look.radiusFull
        color: root.dot
    }
    TextInput {
        id: input
        anchors.left: parent.left
        anchors.leftMargin: Look.space.sm + root.indent + Look.icon.md + Look.space.md
        anchors.right: parent.right
        anchors.rightMargin: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter
        clip: true
        color: Theme.onSurface
        selectionColor: Theme.primaryContainer
        selectedTextColor: Theme.onPrimaryContainer
        font.family: Look.fontFamily
        font.pixelSize: Look.type.body.size
        Accessible.name: root.placeholder
        Keys.onPressed: e => {
            if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) {
                e.accepted = true;
                root.finish(true);
            } else if (e.key === Qt.Key_Escape) {
                e.accepted = true;
                root.finish(false);
            }
        }
        onActiveFocusChanged: if (!activeFocus)
            root.finish(false)

        Label {
            visible: input.text === ""
            anchors.verticalCenter: parent.verticalCenter
            color: Theme.outline
            text: root.placeholder
        }
    }
}
