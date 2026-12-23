import QtQuick
import "../../../../../core"
import "../../../../../modules/mail"
import "../../.."
import "../../../blocks"
import "../.."
import ".."

// Draws ChipTips' tooltip below the hovered recipient after a short rest,
// in this window only, kept inside it: the address, then who it is; a
// stranger's offers Add to contacts (M19's add). Never while sharing.
// Fill the window's content with it.
Item {
    id: root

    readonly property Item item: ChipTips.item && ChipTips.item.Window.window === root.Window.window ? ChipTips.item : null
    readonly property var chip: ChipTips.chip
    // The window it is in (MailPeople.place, for the add's Undo).
    property string place: "view"
    property bool rested: false
    readonly property point at: item && rested ? item.mapToItem(root, 0, item.height + Look.space.xs) : Qt.point(0, 0)
    readonly property string line: chip.kind === "contact" ? "Contact · " + (chip.who?.name ?? "") : chip.kind === "stranger" ? "Not in your contacts" : chip.kind === "invalid" ? "Not an address: fix or remove it" : (chip.name ?? "")

    onItemChanged: {
        rested = false;
        if (item)
            wait.restart();
    }

    Timer {
        id: wait
        interval: 400
        onTriggered: root.rested = true
    }

    Rectangle {
        id: box
        visible: root.item !== null && root.rested && !Mail.sharing
        x: Math.max(Look.space.xs, Math.min(root.width - width - Look.space.xs, root.at.x))
        y: Math.max(Look.space.xs, Math.min(root.height - height - Look.space.xs, root.at.y))
        width: words.implicitWidth + 2 * Look.space.md
        height: words.implicitHeight + 2 * Look.space.sm
        radius: Look.radiusSmall
        color: Theme.surfaceContainer
        border.width: Look.stroke.hairline
        border.color: Theme.outlineVariant

        HoverHandler {
            onHoveredChanged: ChipTips.over = hovered
        }

        Column {
            id: words
            x: Look.space.md
            y: Look.space.sm
            Label {
                role: "bodyStrong"
                text: root.chip.kind === "invalid" ? (root.chip.raw ?? "") : (root.chip.address ?? "")
            }
            Row {
                visible: root.line !== ""
                spacing: Look.space.xs
                Label {
                    role: "label"
                    color: root.chip.kind === "invalid" ? Theme.error : Theme.onSurfaceVariant
                    text: root.line + (root.chip.kind === "stranger" ? " ·" : "")
                }
                Label {
                    visible: root.chip.kind === "stranger"
                    role: "label"
                    color: Theme.primary
                    text: "Add to contacts"
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            MailPeople.addAs(root.place, root.chip.name ?? "", root.chip.address ?? "");
                            ChipTips.close();
                        }
                    }
                }
            }
        }
    }
}
