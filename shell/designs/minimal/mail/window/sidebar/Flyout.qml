import QtQuick
import "../../../../../core"
import "../../../../../modules/mail"
import "../../.."
import "../../../blocks"
import "../.."

// The rail's flyout (RL1a): a list beside the rail (Folders, Labels, Views,
// an account's mailboxes); a choice or a press outside closes it.
//   host (the item it covers: the window's content), title, content (a
//   Component, sized to `width`), show(anchor), close()
Item {
    id: root

    property string title: ""
    property Component content: null
    property Item anchor: null
    property Item host: null

    function show(item: Item): void {
        anchor = item;
    }
    function close(): void {
        anchor = null;
    }

    parent: host
    anchors.fill: parent
    z: 90
    visible: anchor !== null

    Connections {
        target: Mail
        function onViewChanged() {
            root.close();
        }
        function onPageChanged() {
            root.close();
        }
    }

    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.AllButtons
        onPressed: root.close()
    }
    Rectangle {
        id: card
        readonly property point at: root.anchor ? root.anchor.mapToItem(root, root.anchor.width, 0) : Qt.point(0, 0)
        x: at.x + Look.space.sm
        y: Math.max(Look.space.sm, Math.min(at.y - Look.space.sm, root.height - height - Look.space.sm))
        width: MailLook.sidebar - 2 * Look.space.md
        height: Math.min(col.implicitHeight + 2 * Look.space.sm, root.height - 2 * Look.space.sm)
        radius: Look.radiusNormal
        color: Theme.surfaceContainerHigh

        MouseArea {
            anchors.fill: parent
        }
        StyledFlickable {
            anchors.fill: parent
            anchors.margins: Look.space.sm
            contentHeight: col.implicitHeight
            clip: true
            Column {
                id: col
                width: card.width - 2 * Look.space.sm
                Label {
                    leftPadding: Look.space.sm
                    bottomPadding: Look.space.xs
                    role: "caption"
                    font.weight: Look.type.label.weight
                    color: Theme.outline
                    text: root.title
                }
                Loader {
                    width: parent.width
                    active: root.visible
                    sourceComponent: root.content
                }
            }
        }
    }
}
