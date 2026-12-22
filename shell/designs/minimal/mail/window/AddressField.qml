pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// An address field with completion: the last address being typed is
// looked up in mail seen (MailDrafts.contacts); Down/Up pick, Enter or
// Tab or a click takes it. Addresses are separated by commas.
//   text (alias); placeholder; icon; addresses (read, the list);
//   edited() on every change
Column {
    id: root

    property alias text: field.text
    property string placeholder: ""
    property string icon: "person"
    property var found: []
    property int pick: 0
    readonly property var addresses: field.text.split(/[,;]/).map(s => s.trim()).filter(s => s !== "")
    readonly property string typing: {
        const parts = field.text.split(/[,;]/);
        return parts[parts.length - 1].trim();
    }
    signal edited

    function take(i: int): void {
        const parts = field.text.split(/[,;]/).map(s => s.trim()).filter(s => s !== "");
        parts[Math.max(0, parts.length - 1)] = found[i];
        field.text = parts.join(", ") + ", ";
        found = [];
        field.input.cursorPosition = field.text.length;
    }

    function forceActiveFocus(): void {
        field.forceActiveFocus();
    }

    spacing: Look.space.xs

    Timer {
        id: ask
        interval: 150
        onTriggered: {
            const t = root.typing;
            if (t.length < 2 || !field.focused) {
                root.found = [];
                return;
            }
            MailDrafts.contacts(t, list => {
                root.found = list.filter(x => root.addresses.indexOf(x) < 0);
                root.pick = 0;
            });
        }
    }

    Field {
        id: field
        width: root.width
        icon: root.icon
        placeholder: root.placeholder
        onTextChanged: {
            ask.restart();
            root.edited();
        }
        onFocusedChanged: if (!focused)
            root.found = []
        onKeyPressed: event => {
            if (root.found.length === 0)
                return;
            if (event.key === Qt.Key_Down) {
                root.pick = (root.pick + 1) % root.found.length;
                event.accepted = true;
            } else if (event.key === Qt.Key_Up) {
                root.pick = (root.pick + root.found.length - 1) % root.found.length;
                event.accepted = true;
            } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter || event.key === Qt.Key_Tab) {
                root.take(root.pick);
                event.accepted = true;
            } else if (event.key === Qt.Key_Escape) {
                root.found = [];
                event.accepted = true;
            }
        }
    }

    Rectangle {
        visible: root.found.length > 0 && !Mail.sharing
        width: root.width
        height: list.height + 2 * Look.space.xs
        radius: Look.radiusSmall
        color: Look.surfaceColor("highest")
        Column {
            id: list
            x: Look.space.xs
            y: Look.space.xs
            width: parent.width - 2 * Look.space.xs
            Repeater {
                model: root.found
                ListRow {
                    required property string modelData
                    required property int index
                    width: list.width
                    height: Look.control.md
                    radius: Look.radiusSmall
                    selected: index === root.pick
                    onClicked: root.take(index)
                    Label {
                        x: Look.space.md
                        anchors.verticalCenter: parent.verticalCenter
                        width: parent.width - 2 * Look.space.md
                        elide: Text.ElideRight
                        text: modelData
                    }
                }
            }
        }
    }
}
