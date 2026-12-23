pragma Singleton

import Quickshell
import QtQuick
import "../../core"

// Moving conversations (M10 DD2): the selection (Ctrl/Shift click), a
// drag in progress, and the last move's undo (`z`, while the service
// holds the move). Data only; the drag's looks are the design's.
Singleton {
    id: root

    // Selected rows' ids; `anchor` the last clicked one (Shift ranges).
    property var selected: []
    property string anchor: ""
    // A drag: its rows, their account ("" when mixed: no folder takes
    // them), the pointer (scene) and the mailbox id under it.
    property bool dragging: false
    property var dragIds: []
    property string dragAccount: ""
    property point pos: Qt.point(0, 0)
    property string over: ""
    property string overName: ""
    // The list changed during the drag: refreshed when it ends.
    property bool stale: false
    // The last move, in words; undo works while `undoable`.
    property string toast: ""
    property bool undoable: false
    // The service holds a move this long (its HOLD).
    readonly property int hold: 6000

    function isSelected(id: string): bool {
        return selected.indexOf(id) >= 0;
    }

    function clear(): void {
        selected = [];
        anchor = "";
    }

    // A click with modifiers: Ctrl toggles a row, Shift selects up to it.
    function click(row: var, shift: bool): void {
        const rows = Mail.rows;
        if (shift && anchor !== "") {
            const a = rows.findIndex(r => r.id === anchor);
            const b = rows.findIndex(r => r.id === row.id);
            if (a >= 0 && b >= 0) {
                const s = selected.slice();
                for (let i = Math.min(a, b); i <= Math.max(a, b); i++)
                    if (s.indexOf(rows[i].id) < 0)
                        s.push(rows[i].id);
                selected = s;
                return;
            }
        }
        // The open conversation joins the first Ctrl-click.
        const s = selected.length === 0 && Mail.current && Mail.current.id !== row.id ? [Mail.current.id] : selected.slice();
        const i = s.indexOf(row.id);
        if (i >= 0)
            s.splice(i, 1);
        else
            s.push(row.id);
        selected = s;
        anchor = row.id;
    }

    // The rows a drag of `row` carries: the selection when it is in it.
    function rowsFor(row: var): var {
        return isSelected(row.id) ? Mail.rows.filter(r => isSelected(r.id)) : [row];
    }

    function start(row: var): void {
        const rows = rowsFor(row);
        dragIds = rows.map(r => r.id);
        const accs = rows.map(r => r.account).filter((a, i, all) => all.indexOf(a) === i);
        dragAccount = accs.length === 1 ? accs[0] : "";
        over = "";
        dragging = true;
    }

    // The drag ends: dropped on `over`, if any.
    function end(): void {
        if (dragging && over !== "")
            if (over.startsWith("category:")) {
                MailCategories.move(dragIds, over.slice(9));
                clear();
            } else {
                move(dragIds, over, overName);
            }
        dragging = false;
        over = "";
        if (stale) {
            stale = false;
            Mail.refreshList();
        }
    }

    // Moves whole conversations (rows) to a mailbox id or a role.
    function move(ids: var, to: string, name: string): void {
        MailLink.request({
            type: "move",
            ids: ids,
            to: to,
            whole: true
        }, m => {
            if (m.error)
                Mail.error = m.error;
            else
                root.moved(ids.length, name);
        });
        const gone = Mail.rows.filter(r => ids.indexOf(r.id) >= 0);
        Mail.rows = Mail.rows.filter(r => ids.indexOf(r.id) < 0);
        if (Mail.current && gone.some(r => r.thread === Mail.current.thread && r.account === Mail.current.account))
            Mail.open(null, false);
        clear();
    }

    // A word in the same place, without undo (a saved file).
    function say(text: string): void {
        toast = text;
        undoable = false;
        timer.restart();
    }

    function moved(n: int, name: string): void {
        back = null;
        toast = "Moved " + (n === 1 ? "1 conversation" : n + " conversations") + " to " + name;
        undoable = true;
        timer.restart();
    }

    // A change the service holds (a deleted folder): `z` sends `undo`.
    function held(text: string): void {
        back = null;
        toast = text;
        undoable = true;
        timer.restart();
    }

    // A word with its own undo (a discarded draft): `back` runs on z.
    property var back: null
    function offer(text: string, fn: var): void {
        toast = text;
        back = fn;
        undoable = true;
        timer.restart();
    }

    function undo(): void {
        if (!undoable)
            return;
        undoable = false;
        if (back) {
            const fn = back;
            back = null;
            fn();
            toast = "";
            return;
        }
        MailLink.request({
            type: "undo"
        }, m => {
            root.toast = m.error ? "Too late to undo" : "Move undone";
            timer.restart();
            Mail.refreshList();
        });
    }

    Timer {
        id: timer
        interval: root.hold
        onTriggered: {
            root.undoable = false;
            root.back = null;
            root.toast = "";
        }
    }

    Connections {
        target: Mail
        function onViewChanged() {
            root.clear();
        }
    }
}
