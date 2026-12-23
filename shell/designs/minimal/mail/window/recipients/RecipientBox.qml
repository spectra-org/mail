pragma ComponentBehavior: Bound

import QtQuick
import "../../../../../core"
import "../../../../../modules/mail"
import "../../.."
import "../../../blocks"
import "../.."
import ".."
import "addresses.js" as Addr

// The address field's frame (M22 RC1): a rounded rectangle (chips wrap)
// with the lead icon, the recipients as chips and the input after them on
// the same line. It grows to four lines, then scrolls inside itself;
// unfocused it folds to the chips of the first line and "+N more".
// Sharing: grey chips, no typed text.
//   chips (the pieces' text), selected, icon, placeholder, input (read);
//   picked(i), removed(i), edit(i), keyPressed(event)
Rectangle {
    id: root

    property var chips: []
    property int selected: -1
    property string icon: "person"
    property string placeholder: ""
    readonly property alias input: input
    readonly property bool focused: input.activeFocus
    readonly property var entries: chips.map(c => Addr.parse(c))
    readonly property bool folded: !focused && !Mail.sharing && fold < entries.length
    readonly property int line: Look.control.sm
    readonly property int lines: 4
    // How many chips fit on the first line beside "+N more" (room kept for it).
    readonly property int fold: {
        MailPeople.who;
        const n = rep.count, w = flow.width, gap = flow.spacing;
        let sum = 0;
        for (let i = 0; i < n; i++)
            sum += (rep.itemAt(i)?.implicitWidth ?? 0) + gap;
        if (sum - gap <= w)
            return n;
        let used = Look.space.xxl * 3;
        for (let i = 0; i < n; i++) {
            used += (rep.itemAt(i)?.implicitWidth ?? 0) + gap;
            if (used > w)
                return Math.max(1, i);
        }
        return n;
    }
    signal picked(int index)
    signal removed(int index)
    signal edit(int index)
    signal keyPressed(var event)

    implicitHeight: flick.height + 2 * Look.space.sm
    radius: Look.radiusNormal
    color: Theme.surfaceContainerHigh
    border.width: focused ? Look.stroke.ring : 0
    border.color: Theme.primary

    // A press beside the chips types there.
    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.IBeamCursor
        onClicked: {
            input.forceActiveFocus();
            input.cursorPosition = input.text.length;
        }
    }

    Icon {
        id: lead
        x: Look.space.md
        y: Look.space.sm + (root.line - height) / 2
        size: Look.icon.lg
        name: root.icon
        color: root.focused ? Theme.primary : Theme.onSurfaceVariant
    }

    StyledFlickable {
        id: flick
        x: lead.x + lead.width + Look.space.sm
        y: Look.space.sm
        width: root.width - x - Look.space.md
        height: root.folded ? root.line : Math.min(flow.height, root.lines * root.line + (root.lines - 1) * flow.spacing)
        contentHeight: flow.height
        interactive: contentHeight > height
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        Flow {
            id: flow
            width: flick.width
            spacing: Look.space.xs
            // The end of the last chip's line, where the input goes.
            readonly property real end: {
                const last = rep.count > 0 ? rep.itemAt(root.folded ? Math.min(root.fold, rep.count) - 1 : rep.count - 1) : null;
                return last ? last.x + last.width + spacing + (more.visible ? more.width + spacing : 0) : 0;
            }
            onHeightChanged: root.reveal()

            Repeater {
                id: rep
                model: root.entries
                RecipientChip {
                    id: chip
                    required property var modelData
                    required property int index
                    visible: !root.folded || index < root.fold
                    entry: modelData
                    who: MailPeople.who[modelData.address]
                    selected: index === root.selected
                    onPicked: root.picked(index)
                    onRemoved: root.removed(index)
                    onEdit: root.edit(index)
                    onHoveredChanged: hovered ? ChipTips.show(chip, {
                        address: chip.entry.address,
                        name: chip.entry.name,
                        raw: chip.entry.raw,
                        who: chip.who,
                        kind: chip.kind
                    }) : ChipTips.hide(chip)
                }
            }
            Rectangle {
                id: more
                visible: root.folded
                implicitWidth: moreLabel.implicitWidth + 2 * Look.space.md
                width: implicitWidth
                height: root.line
                radius: Look.radiusFull
                color: Theme.primaryContainer
                Label {
                    id: moreLabel
                    anchors.centerIn: parent
                    role: "bodyStrong"
                    color: Theme.primary
                    text: "+" + (root.entries.length - root.fold) + " more"
                }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: input.forceActiveFocus()
                }
            }
            Row {
                visible: Mail.sharing
                height: root.line
                spacing: Look.space.xs
                Icon {
                    anchors.verticalCenter: parent.verticalCenter
                    name: "visibility_off"
                    size: Look.icon.sm
                    color: Theme.error
                }
                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    role: "caption"
                    color: Theme.error
                    text: "sharing"
                }
            }
            TextInput {
                id: input
                readonly property real room: flow.width - flow.end
                // Folded and empty it keeps a sliver: Tab still stops here.
                width: Mail.sharing ? 1 : root.folded && text === "" ? 1 : room >= Look.space.xxl * 3 || flow.end === 0 ? Math.max(1, room) : flow.width
                height: root.line
                opacity: Mail.sharing ? 0 : 1
                focus: true
                activeFocusOnTab: true
                verticalAlignment: TextInput.AlignVCenter
                clip: true
                color: Theme.onSurface
                selectionColor: Theme.primary
                selectedTextColor: Theme.onPrimary
                font.family: Look.fontFamily
                font.pixelSize: Look.type.input.size
                font.weight: Look.type.input.weight
                font.variableAxes: ({
                        "wght": Look.type.input.weight
                    })
                Keys.onPressed: event => root.keyPressed(event)
                onActiveFocusChanged: root.reveal()

                Text {
                    anchors.fill: parent
                    verticalAlignment: Text.AlignVCenter
                    visible: input.text.length === 0 && !input.preeditText && root.chips.length === 0 && !Mail.sharing
                    text: root.placeholder
                    textFormat: Text.PlainText
                    color: Theme.outline
                    font: input.font
                    elide: Text.ElideRight
                }
            }
        }
    }

    function chipAt(i: int): Item {
        return rep.itemAt(i);
    }

    // The caret's line in view while typing.
    function reveal(): void {
        if (focused)
            Qt.callLater(() => flick.contentY = Math.max(0, flow.height - flick.height));
    }
}
