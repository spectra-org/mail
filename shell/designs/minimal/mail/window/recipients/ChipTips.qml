pragma Singleton

import QtQuick

// The one recipient tooltip (M22): the hovered chip and who it is;
// ChipTip draws it in the chip's window. It stays while the pointer is on
// the tooltip itself (a stranger's Add to contacts).
QtObject {
    id: root

    property Item item: null
    // { address, name, who, kind }
    property var chip: ({})
    property bool over: false

    function show(at: Item, what: var): void {
        leave.stop();
        item = at;
        chip = what;
    }
    function hide(at: Item): void {
        if (item === at)
            leave.restart();
    }
    function close(): void {
        leave.stop();
        item = null;
        over = false;
    }

    // Time to move from the chip onto the tooltip.
    property Timer leave: Timer {
        interval: 300
        onTriggered: if (!root.over)
            root.item = null
    }
    onOverChanged: if (!over && item)
        leave.restart()
}
