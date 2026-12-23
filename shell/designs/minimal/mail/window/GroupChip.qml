pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."
import "recipients"

// A group of Contacts in an address field (CG3): one chip, "Family · 3 of 4"
// and where it goes (Bcc or the field). Unfolded it lists the members: a
// click drops one for this mail (struck out, a click takes it back), the
// members without an address are named, and "Send as To/Bcc" switches.
//   group: { id, name, field, bcc, members, dropped, skipped, open }
//   edited(group): a changed copy; removed()
Column {
    id: root

    property var group: ({})
    readonly property var members: group.members ?? []
    readonly property var dropped: group.dropped ?? []
    readonly property var skipped: group.skipped ?? []
    readonly property int sending: members.filter(m => !isDropped(m)).length
    signal edited(var group)
    signal removed

    function addr(m: string): string {
        const a = m.lastIndexOf("<");
        return (a >= 0 ? m.slice(a + 1, m.lastIndexOf(">")) : m).trim().toLowerCase();
    }
    function nameOf(m: string): string {
        const a = m.lastIndexOf("<");
        const n = a > 0 ? m.slice(0, a).trim() : "";
        return n !== "" ? n : m.trim();
    }
    function isDropped(m: string): bool {
        return dropped.some(d => addr(d) === addr(m));
    }
    function change(k: string, v: var): void {
        const g = Object.assign({}, group);
        g[k] = v;
        edited(g);
    }
    function toggle(m: string): void {
        change("dropped", isDropped(m) ? dropped.filter(d => addr(d) !== addr(m)) : dropped.concat([addr(m)]));
    }
    readonly property string where: group.bcc ? "Bcc" : (group.field === "cc" ? "Cc" : group.field === "bcc" ? "Bcc" : "To")
    readonly property string tip: {
        const out = skipped.map(n => n + ": no email");
        const left = members.filter(m => isDropped(m)).map(m => nameOf(m));
        if (left.length > 0)
            out.push(left.join(", ") + " left out for this mail");
        return out.join(" · ");
    }

    spacing: Look.space.xs

    Row {
        spacing: Look.space.sm
        Rectangle {
            id: chip
            width: chipRow.implicitWidth + Look.space.sm + Look.space.xs
            height: Look.control.sm
            radius: Look.radiusFull
            color: Theme.tertiaryContainer
            Row {
                id: chipRow
                x: Look.space.sm
                anchors.verticalCenter: parent.verticalCenter
                spacing: Look.space.xs
                Icon {
                    anchors.verticalCenter: parent.verticalCenter
                    name: "group"
                    filled: false
                    size: Look.icon.md
                    color: Theme.onTertiaryContainer
                }
                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    role: "label"
                    color: Theme.onTertiaryContainer
                    visible: !Mail.sharing
                    text: root.group.name + " · " + root.sending + " of " + (root.members.length + root.skipped.length)
                }
                Rectangle {
                    visible: Mail.sharing
                    anchors.verticalCenter: parent.verticalCenter
                    width: Look.space.xxl * 2
                    height: Look.space.sm
                    radius: Look.radiusFull
                    color: Theme.onTertiaryContainer
                    opacity: 0.4
                }
                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    role: "caption"
                    color: Theme.onTertiaryContainer
                    opacity: 0.8
                    text: root.where
                }
                IconButton {
                    anchors.verticalCenter: parent.verticalCenter
                    size: "sm"
                    kind: "plain"
                    width: Look.control.sm - Look.space.sm
                    height: width
                    contentColor: Theme.onTertiaryContainer
                    icon: root.group.open ? "expand_less" : "expand_more"
                    accessibleName: root.group.open ? "Fold" : "Unfold"
                    onClicked: root.change("open", !root.group.open)
                }
                IconButton {
                    anchors.verticalCenter: parent.verticalCenter
                    size: "sm"
                    kind: "plain"
                    width: Look.control.sm - Look.space.sm
                    height: width
                    contentColor: Theme.onTertiaryContainer
                    icon: "close"
                    accessibleName: "Remove " + root.group.name
                    onClicked: root.removed()
                }
            }
        }
        Label {
            anchors.verticalCenter: parent.verticalCenter
            visible: root.tip !== "" && !Mail.sharing
            width: Math.max(0, root.width - chip.width - Look.space.sm)
            elide: Text.ElideRight
            role: "bodySmall"
            color: root.skipped.length > 0 ? Theme.yellow : Theme.onSurfaceVariant
            text: root.tip
        }
    }

    Item {
        visible: (root.group.open ?? false) && !Mail.sharing
        width: root.width
        height: visible ? people.height : 0
        Rectangle {
            width: 2
            height: parent.height
            radius: 1
            color: Theme.tertiary
            opacity: 0.4
        }
        Flow {
            id: people
            x: Look.space.lg
            width: parent.width - x
            spacing: Look.space.xs
            Repeater {
                model: root.members
                MemberChip {
                    required property string modelData
                    readonly property bool gone: root.isDropped(modelData)
                    icon: gone ? "undo" : ""
                    text: root.nameOf(modelData)
                    opacity: gone ? 0.45 : 1
                    onClicked: root.toggle(modelData)
                }
            }
            MemberChip {
                kind: "outline"
                icon: root.group.bcc ? "person" : "visibility_off"
                text: root.group.bcc ? "Send as " + (root.group.field === "cc" ? "Cc" : "To") : "Send as Bcc"
                onClicked: root.change("bcc", !root.group.bcc)
            }
        }
    }
}
