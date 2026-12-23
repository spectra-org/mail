import QtQuick
import "../../../../core"
import "../.."
import "../../blocks"
import ".."

// Draws Tips' tooltip over the whole window after a short rest, kept
// inside it. Fill the window's content with it.
Item {
    id: root

    readonly property Item item: Tips.item
    property bool rested: false
    readonly property point at: {
        if (!item || !rested)
            return Qt.point(0, 0);
        const right = Tips.side === "right";
        const p = item.mapToItem(root, right ? item.width + Look.space.sm : item.width / 2, right ? item.height / 2 : item.height + Look.space.xs);
        return right ? Qt.point(p.x, p.y - box.height / 2) : Qt.point(p.x - box.width / 2, p.y);
    }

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
        visible: root.item !== null && root.rested
        x: Math.max(Look.space.xs, Math.min(root.width - width - Look.space.xs, root.at.x))
        y: Math.max(Look.space.xs, Math.min(root.height - height - Look.space.xs, root.at.y))
        width: words.implicitWidth + 2 * Look.space.md
        height: Look.control.sm - Look.space.xs
        radius: Look.radiusSmall
        color: Theme.surfaceContainerHigh
        Label {
            id: words
            anchors.centerIn: parent
            role: "label"
            text: Tips.text
        }
    }
}
