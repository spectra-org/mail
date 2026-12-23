pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// An address field with completion: the last address being typed is
// looked up in Contacts and in mail seen (MailDrafts.complete: groups
// first); Down/Up pick, Enter or Tab or a click takes it. Addresses are
// separated by commas. A group becomes a chip above the field (CG3,
// GroupChip), to Bcc unless `[compose] group_bcc = false`.
//   text (alias); placeholder; icon; field ("to", "cc", "bcc");
//   addresses (read, the list); groups (the chips); edited() on every change
Column {
    id: root

    property alias text: field.text
    property string placeholder: ""
    property string icon: "person"
    property string field: "to"
    property var groups: []
    property var found: []
    property int pick: 0
    readonly property var addresses: field.text.split(/[,;]/).map(s => s.trim()).filter(s => s !== "")
    readonly property string typing: {
        const parts = field.text.split(/[,;]/);
        return parts[parts.length - 1].trim();
    }
    signal edited

    function label(c: var): string {
        if (c.kind === "group")
            return c.name + " · " + c.with_email + " of " + c.members + " with email";
        return c.name ? c.name + " <" + c.address + ">" : c.address;
    }

    // A group of Contacts by id, as it is now.
    function addGroup(id: string): void {
        MailDrafts.expand(id, e => {
            if (!e || root.groups.some(g => g.id === e.group))
                return;
            root.groups = root.groups.concat([
                {
                    id: e.group,
                    name: e.name,
                    field: root.field,
                    bcc: Mail.state?.compose?.group_bcc ?? true,
                    members: e.addresses,
                    dropped: [],
                    skipped: e.skipped,
                    open: false
                }
            ]);
            root.edited();
        });
    }

    function take(i: int): void {
        const c = found[i];
        if (c.kind === "group") {
            const keep = field.text.split(/[,;]/).map(s => s.trim()).filter(s => s !== "").slice(0, -1);
            field.text = keep.length > 0 ? keep.join(", ") + ", " : "";
            found = [];
            addGroup(c.id);
            return;
        }
        const parts = field.text.split(/[,;]/).map(s => s.trim()).filter(s => s !== "");
        parts[Math.max(0, parts.length - 1)] = label(c);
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
            MailDrafts.complete(t, list => {
                root.found = list.filter(x => x.kind === "group" ? !root.groups.some(g => g.id === x.id) : !root.addresses.some(a => a.indexOf(x.address) >= 0));
                root.pick = 0;
            });
        }
    }

    Repeater {
        model: root.groups
        GroupChip {
            required property var modelData
            required property int index
            width: root.width
            group: modelData
            onEdited: g => {
                const all = root.groups.slice();
                all[index] = g;
                root.groups = all;
                root.edited();
            }
            onRemoved: {
                root.groups = root.groups.filter((_, j) => j !== index);
                root.edited();
            }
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
                    id: row
                    required property var modelData
                    required property int index
                    readonly property bool group: modelData.kind === "group"
                    readonly property bool known: modelData.kind === "contact"
                    width: list.width
                    height: Look.control.lg
                    radius: Look.radiusSmall
                    selected: index === root.pick
                    onClicked: root.take(index)
                    // As a row or a header shows a person (M19): the
                    // contact's photo (else initials), the name, the address
                    // under it; a group by its icon and its count.
                    Item {
                        id: who
                        x: Look.space.md
                        anchors.verticalCenter: parent.verticalCenter
                        width: MailLook.avatar
                        height: MailLook.avatar
                        Avatar {
                            anchors.fill: parent
                            visible: !row.group
                            name: row.modelData.name || row.modelData.address
                            photo: row.known ? (row.modelData.photo ?? "") : ""
                        }
                        Rectangle {
                            anchors.fill: parent
                            visible: row.group
                            radius: Look.radiusFull
                            color: Theme.tertiaryContainer
                            Icon {
                                anchors.centerIn: parent
                                name: "group"
                                filled: false
                                color: Theme.onTertiaryContainer
                            }
                        }
                    }
                    Column {
                        x: who.x + who.width + Look.space.md
                        anchors.verticalCenter: parent.verticalCenter
                        width: parent.width - x - Look.space.md
                        Label {
                            width: parent.width
                            elide: Text.ElideRight
                            role: "bodyStrong"
                            color: row.fg
                            text: row.group ? row.modelData.name : (row.modelData.name || row.modelData.address)
                        }
                        Label {
                            width: parent.width
                            visible: text !== ""
                            elide: Text.ElideRight
                            role: "bodySmall"
                            color: row.fgVariant
                            text: row.group ? row.modelData.with_email + " of " + row.modelData.members + " with email" : (row.modelData.name ? row.modelData.address : "")
                        }
                    }
                }
            }
        }
    }
}
