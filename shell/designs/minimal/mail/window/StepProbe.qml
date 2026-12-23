import QtQuick
import Quickshell
import "../../../../core"
import "../../../../modules/mail"

// tools/budget-probe with PROBE_STEPS (only under SPECTRA_MAIL_PROBE): `j`
// that many times over the list, as a key would. Stepped (each after the
// last one settled) it prints per step the ms to the row's buttons and to
// its full tint, to the reader drawn, and what the step cost: rows built,
// HTML views built, list and thread answers, requests, and the longest
// stall of the GUI thread (a 16 ms timer's lateness). Held
// (PROBE_HELD=1: a key repeat every 33 ms) it prints the stalls while the
// key is down and the ms from the last key to the reader drawn. Counts
// and times only, nothing of a mail.
//   list (MailList); view (its ListView)
Item {
    id: root

    required property var list
    required property var view
    readonly property int steps: parseInt(Quickshell.env("PROBE_STEPS") ?? "0") || 0
    readonly property bool held: Quickshell.env("PROBE_HELD") === "1"
    property int done: 0
    property real t0: 0
    property real actionsAt: -1
    property real tintAt: -1
    property real readerAt: -1
    property real settledAt: 0
    property bool messagesIn: false
    property real stall: 0
    property real tick: 0
    property var counts: ({})
    property var all: []

    function count(k: string): void {
        const c = Object.assign({}, counts);
        c[k] = (c[k] ?? 0) + 1;
        counts = c;
    }
    function row(): var {
        const d = view.itemAtIndex(list.index);
        return d ? d.children[1] : null;
    }
    // The row's tint as drawn: the most opaque secondaryContainer layer
    // that covers the row.
    function tint(r: var): real {
        let o = 0;
        for (const c of r.children)
            if (c.color !== undefined && c.width === r.width && Qt.colorEqual(c.color, Theme.secondaryContainer))
                o = Math.max(o, c.opacity * (c.visible ? 1 : 0));
        return o;
    }
    function actions(r: var): bool {
        for (const c of r.children)
            if (c.objectName === "rowActions" || (c.item && c.item.objectName === "rowActions"))
                return c.visible && (c.item ? c.item.visible : true);
        return false;
    }
    function begin(): void {
        counts = {};
        stall = 0;
        actionsAt = tintAt = readerAt = -1;
        messagesIn = false;
        t0 = Date.now();
        settledAt = t0;
        list.step(1);
    }
    function report(): void {
        const c = counts;
        const s = {
            actions: actionsAt - t0,
            tint: tintAt - t0,
            reader: readerAt - t0,
            stall: Math.round(stall),
            rows: c.rows ?? 0,
            html: c.html ?? 0,
            lists: c.list ?? 0,
            threads: c.thread ?? 0,
            requests: c.request ?? 0
        };
        all.push(s);
        console.log("MAIL STEP " + done + " actions " + s.actions + " tint " + s.tint + " reader " + s.reader + " stall " + s.stall + " rows " + s.rows + " html " + s.html + " lists " + s.lists + " threads " + s.threads + " requests " + s.requests);
    }
    function summary(): void {
        const med = k => {
            const v = all.map(s => s[k]).sort((a, b) => a - b);
            return v[Math.floor(v.length / 2)];
        };
        const max = k => Math.max(...all.map(s => s[k]));
        console.log("MAIL STEPS " + all.length + " median actions " + med("actions") + " tint " + med("tint") + " reader " + med("reader") + " stall " + med("stall") + " (max " + max("stall") + ") rows " + med("rows") + " html " + med("html") + " lists " + med("lists") + " threads " + med("threads"));
        console.log("MAIL STEPS done");
    }

    Connections {
        target: MailLink
        function onRequested(obj) {
            root.count("request");
            if (obj.type === "list" || obj.type === "thread")
                root.count(obj.type);
        }
    }
    Connections {
        target: MailProbe
        function onCounted(k) {
            root.count(k);
        }
    }
    Connections {
        target: Mail
        function onMessagesChanged() {
            root.settledAt = Date.now();
            if (Mail.messages.length > 0)
                root.messagesIn = true;
        }
        function onRowsChanged() {
            root.settledAt = Date.now();
        }
    }
    Connections {
        target: root.view.Window.window
        function onFrameSwapped() {
            if (root.t0 === 0)
                return;
            const now = Date.now();
            const r = root.row();
            if (r && root.actionsAt < 0 && root.actions(r))
                root.actionsAt = now;
            if (r && root.tintAt < 0 && root.tint(r) >= 0.99)
                root.tintAt = now;
            if (root.messagesIn && root.readerAt < 0)
                root.readerAt = now;
        }
    }
    // The GUI thread's stalls: how late a 16 ms timer fires.
    Timer {
        running: root.t0 > 0
        interval: 16
        repeat: true
        onTriggered: {
            const now = Date.now();
            if (root.tick > 0)
                root.stall = Math.max(root.stall, now - root.tick - 16);
            root.tick = now;
        }
    }
    // Stepped: the next `j` once the last step settled (its reader drawn,
    // nothing new for 500 ms).
    Timer {
        id: pace
        interval: root.held ? 33 : 50
        repeat: true
        onTriggered: {
            if (root.held) {
                if (root.done < root.steps) {
                    if (root.done === 0) {
                        root.begin();
                    } else {
                        root.list.step(1);
                        root.messagesIn = false;
                        root.readerAt = -1;
                        root.t0 = Date.now();
                    }
                    root.done += 1;
                } else if (root.readerAt > 0 && Date.now() - root.settledAt > 500) {
                    running = false;
                    console.log("MAIL HELD " + root.steps + " keys stall max " + Math.round(root.stall) + " reader after the last key " + (root.readerAt - root.t0) + " rows " + (root.counts.rows ?? 0) + " html " + (root.counts.html ?? 0) + " lists " + (root.counts.list ?? 0) + " threads " + (root.counts.thread ?? 0));
                    console.log("MAIL STEPS done");
                }
                return;
            }
            if (root.done > 0 && (root.readerAt < 0 || root.tintAt < 0 || Date.now() - root.settledAt < 500))
                return;
            if (root.done > 0)
                root.report();
            if (root.done >= root.steps) {
                running = false;
                root.summary();
                return;
            }
            root.done += 1;
            root.begin();
        }
    }
    // Starts once the first rows are drawn and the window is idle.
    Timer {
        running: root.view.drawn
        interval: 1500
        onTriggered: pace.start()
    }
}
