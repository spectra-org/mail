pragma ComponentBehavior: Bound

import QtQuick
import Quickshell
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// The list pane (MW1): the view's name and counts, the search field
// (every account, `/`), the conversations grouped by day.
//   now; searchField (for `/`); keysAsked() (the keys button); current
//   index follows Mail.current
Item {
    id: root

    property var now: new Date()
    property alias searchField: search
    // Room kept at the right of the title row (the window's own buttons).
    property real inset: 0
    // The keys button: MailView opens the sheet.
    signal keysAsked
    readonly property int index: Mail.rows.findIndex(r => Mail.current && r.id === Mail.current.id)
    // The last move was a key (j, k): the open row shows its quick
    // actions (M20) until the pointer moves over the list.
    property bool keyed: false

    function step(d: int): void {
        if (Mail.rows.length === 0)
            return;
        const i = Math.max(0, Math.min(Mail.rows.length - 1, (index < 0 ? -1 : index) + d));
        Mail.open(Mail.rows[i], true);
        list.positionViewAtIndex(i, ListView.Contain);
        keyed = true;
    }

    HoverHandler {
        property point at
        onPointChanged: {
            const p = point.scenePosition;
            if (p.x !== at.x || p.y !== at.y) {
                at = p;
                root.keyed = false;
            }
        }
    }

    // One rhythm with the list below: the field and the chips share the
    // rows' left edge (list.x), the title the rows' text inset (space.md).
    Column {
        id: head
        x: list.x
        y: MailLook.pad
        width: list.width
        spacing: Look.space.md

        Item {
            x: Look.space.md
            width: parent.width - 2 * Look.space.md - root.inset
            height: Math.max(names.height, keys.height)
            Row {
                id: names
                anchors.verticalCenter: parent.verticalCenter
                spacing: Look.space.md
                Label {
                    role: "headline"
                    text: Mail.query !== "" ? "Search" : Mail.viewName(Mail.view)
                }
                Label {
                    anchors.baseline: parent.children[0].baseline
                    role: "bodySmall"
                    color: Theme.outline
                    text: Mail.query !== "" ? Mail.total + " found" : (Mail.state.unread ?? 0) + " unread · " + Mail.accounts.length + (Mail.accounts.length === 1 ? " account" : " accounts")
                }
            }
            IconButton {
                id: keys
                objectName: "mailKeys"
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                size: "sm"
                kind: "plain"
                icon: "keyboard"
                accessibleName: "Keys (?)"
                onClicked: root.keysAsked()
                Tip {
                    text: "All keys (?)"
                }
            }
        }
        Field {
            id: search
            width: parent.width
            icon: "search"
            placeholder: "Search all accounts"
            hint: search.focused ? "" : "/"
            onAccepted: Mail.search(text)
            onTextChanged: if (text === "" && Mail.query !== "")
                Mail.search("")
            // A view picked elsewhere ends the search: the field empties too.
            Connections {
                target: Mail
                function onQueryChanged() {
                    if (Mail.query === "" && search.text !== "")
                        search.text = "";
                }
            }
            onKeyPressed: event => {
                if (event.key === Qt.Key_Escape) {
                    search.text = "";
                    list.forceActiveFocus();
                    event.accepted = true;
                } else if (event.key === Qt.Key_Down) {
                    list.forceActiveFocus();
                    root.step(1);
                    event.accepted = true;
                }
            }
        }
        CategoryTabs {
            width: parent.width
        }
        QuickFilters {}
    }

    StyledListView {
        id: list
        objectName: "mailList"
        anchors.top: head.bottom
        anchors.topMargin: Look.space.sm
        anchors.bottom: parent.bottom
        x: Look.space.sm
        width: root.width - 2 * Look.space.sm
        clip: true
        // A count, each row read by its index: a new list of the same length
        // (a mark, a refresh) updates the rows in place instead of building
        // them all again.
        model: Mail.rows.length
        // A mouse drag moves mail (M10 DD2), it doesn't flick the list; the
        // wheel and the touchpad still scroll it: WheelScroll is off in a
        // view that isn't interactive, so it is turned on here
        // (tools/gallery/list-probe.qml checks both).
        interactive: false
        wheel.enabled: true
        spacing: 2
        // tools/budget-probe: the first frame with rows in it.
        property bool drawn: false
        Connections {
            target: MailProbe.on && !list.drawn && list.count > 0 ? list.Window.window : null
            function onFrameSwapped() {
                if (list.drawn)
                    return;
                list.drawn = true;
                MailProbe.at("drawn");
            }
        }
        delegate: Column {
            id: d
            required property int index
            readonly property var modelData: Mail.rows[index] ?? ({})
            readonly property string day: MailLook.day(modelData.date, root.now)
            readonly property bool first: index === 0 || MailLook.day(Mail.rows[index - 1]?.date ?? 0, root.now) !== day
            width: list.width
            Component.onCompleted: MailProbe.count("rows")

            // The day's heading over its first conversation.
            Label {
                visible: d.first
                leftPadding: Look.space.md
                topPadding: d.index === 0 ? Look.space.xs : Look.space.md
                bottomPadding: Look.space.xs
                role: "caption"
                font.weight: Look.type.label.weight
                color: Theme.outline
                text: d.day
            }
            MailRow {
                id: mr
                width: list.width
                row: d.modelData
                now: root.now
                picked: Mail.current !== null && Mail.current.id === d.modelData.id || MailMove.isSelected(d.modelData.id)
                opacity: MailMove.dragging && MailMove.dragIds.indexOf(d.modelData.id) >= 0 ? 0.4 : 1
                actions: !MailMove.dragging && (root.keyed ? Mail.current?.id === d.modelData.id : mr.pointed)
                onClicked: {
                    MailMove.clear();
                    Mail.open(d.modelData, false);
                }

                // Over the row's own click: a click opens, Ctrl or Shift selects,
                // a press-drag carries the row (or the selection) to a folder.
                MouseArea {
                    id: drag
                    property point from
                    property bool active: false
                    property bool dragged: false
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    preventStealing: true
                    onPressed: m => {
                        from = Qt.point(m.x, m.y);
                        dragged = false;
                    }
                    onPositionChanged: m => {
                        if (!active && Math.hypot(m.x - from.x, m.y - from.y) > Qt.styleHints.startDragDistance) {
                            active = true;
                            dragged = true;
                            MailMove.start(d.modelData);
                        }
                        if (active)
                            MailMove.pos = mapToItem(null, m.x, m.y);
                    }
                    onReleased: if (active) {
                        active = false;
                        MailMove.end();
                    }
                    onCanceled: if (active) {
                        active = false;
                        MailMove.end();
                    }
                    onClicked: m => {
                        if (dragged)
                            return;
                        if (m.modifiers & (Qt.ControlModifier | Qt.ShiftModifier))
                            MailMove.click(d.modelData, (m.modifiers & Qt.ShiftModifier) !== 0);
                        else
                            mr.clicked();
                    }
                    // Gone mid-drag (the list changed under it): the drag ends.
                    Component.onDestruction: if (active)
                        MailMove.end()
                }
            }
        }
    }

    Loader {
        active: MailProbe.on && (Quickshell.env("PROBE_STEPS") ?? "") !== ""
        sourceComponent: StepProbe {
            list: root
            view: list
        }
    }

    Label {
        visible: Mail.rows.length === 0 && !Mail.loading
        anchors.centerIn: list
        width: list.width - 2 * MailLook.pad
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        color: Theme.outline
        text: Mail.error !== "" ? Mail.error : Mail.accounts.length === 0 ? "No accounts yet: Add account in the sidebar." : Mail.query !== "" ? "Nothing found." : "Nothing here."
    }
}
