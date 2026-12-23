pragma ComponentBehavior: Bound

import QtQuick
import "../../../../../core"
import "../../../../../modules/mail"
import "../../.."
import "../../../blocks"

// The sidebar's menu for a folder, a label or an account (M24 FM1a):
// New folder (inside), New label, Rename, Delete; what the account can't
// do is greyed with the reason. A choice, Esc or a press outside closes it.
//   host (the item it covers: the sidebar)
Item {
    id: root

    property Item host: null
    readonly property var box: MailBoxes.menuBox
    readonly property var caps: MailBoxes.caps(box?.account ?? "")
    readonly property bool mine: MailBoxes.editable(box)
    readonly property bool tag: box?.kind === "tag"
    readonly property var items: !box ? [] : mine ? [
        {
            icon: "create_new_folder",
            text: "New folder inside",
            note: tag ? "labels don’t nest" : caps.nest ? "" : "folders don’t nest here",
            run: () => MailBoxes.startMaking(box.account, "folder", box.id)
        },
        {
            icon: "edit",
            text: "Rename",
            note: "",
            run: () => MailBoxes.startRenaming(box.id)
        },
        {
            icon: "delete",
            text: tag ? "Delete label…" : "Delete folder…",
            note: "",
            danger: true,
            run: () => MailBoxes.startDeleting(box.id)
        }
    ] : [
        {
            icon: "create_new_folder",
            text: "New folder",
            note: caps.folders ? "" : "no folders of its own",
            run: () => MailBoxes.startMaking(box.account, "folder", "")
        },
        {
            icon: "new_label",
            text: "New label",
            note: caps.labels ? "" : "no labels here",
            run: () => MailBoxes.startMaking(box.account, "tag", "")
        }
    ]

    parent: host
    anchors.fill: parent
    z: 95
    visible: box !== null && MailBoxes.menuAt !== null

    MouseArea {
        anchors.fill: parent
        onPressed: MailBoxes.closeMenu()
    }

    Surface {
        id: pop
        readonly property point at: MailBoxes.menuAt ? root.mapFromItem(MailBoxes.menuAt, MailBoxes.menuAt.width, MailBoxes.menuAt.height) : Qt.point(0, 0)
        level: "highest"
        floating: true
        radius: Look.radiusNormal
        width: 260
        height: col.height + 2 * Look.space.xs
        x: Math.max(Look.space.sm, Math.min(at.x - width, root.width - width - Look.space.sm))
        y: Math.min(at.y + Look.space.xs, root.height - height - Look.space.sm)
        focus: root.visible
        Keys.onEscapePressed: MailBoxes.closeMenu()

        Column {
            id: col
            x: Look.space.xs
            y: Look.space.xs
            width: pop.width - 2 * Look.space.xs

            Repeater {
                model: root.items
                ListRow {
                    id: row
                    required property var modelData
                    readonly property bool off: modelData.note !== ""
                    width: col.width
                    height: Look.control.sm
                    radius: Look.radiusSmall
                    enabled: !off
                    Accessible.name: modelData.text
                    onClicked: modelData.run()

                    Icon {
                        id: ic
                        x: Look.space.sm
                        anchors.verticalCenter: parent.verticalCenter
                        name: row.modelData.icon
                        size: Look.icon.md
                        color: row.off ? Theme.outline : row.modelData.danger ? Theme.error : Theme.onSurfaceVariant
                    }
                    Label {
                        anchors.left: ic.right
                        anchors.leftMargin: Look.space.md
                        anchors.verticalCenter: parent.verticalCenter
                        color: row.off ? Theme.outline : row.modelData.danger ? Theme.error : Theme.onSurface
                        text: row.modelData.text
                    }
                    Label {
                        anchors.right: parent.right
                        anchors.rightMargin: Look.space.sm
                        anchors.verticalCenter: parent.verticalCenter
                        role: "caption"
                        color: Theme.outline
                        text: row.modelData.note
                    }
                }
            }
        }
    }
}
