import Quickshell
import QtQuick
import QtTest
import "shell/core"
import "shell/modules/mail"
import "shell/designs/minimal"
import "shell/designs/minimal/mail/window"
import "fake.js" as Fake

// The mail list under real input, off-screen (render.sh with
// GALLERY_ENTRY=list-probe.qml): 200 made-up conversations; the mouse
// wheel scrolls the list, `j` keeps the current row in view, a press-drag
// on a row carries it (DD2) without moving the list. The keys button has
// its tooltip and opens the sheet (MB1a). A row's quick actions (M20)
// show on hover and after j, name their keys, send what their keys send,
// and never open, select or drag the row. After j the open row is tinted
// at once; a held j loads only the conversation it rests on; a list of
// the same length keeps its rows built. Prints
// "GALLERY OK list" or "GALLERY FAIL list: …".
ShellRoot {
    id: root

    readonly property var rows: Array.from({
        length: 200
    }, (_, i) => Fake.row(1000 + i, "Personal", "Sender " + i, "s" + i + "@example.org", "Subject " + i, "Snippet " + i, Fake.rows[0].date - i * 3600))
    property var list: null
    property var fails: []
    // Marks and moves sent to the service (MailLink.requested).
    property var sent: []
    // Conversations asked for (their threads).
    property var threads: []
    property real mark: 0

    function same(a: var, b: var): bool {
        return key(a) === key(b);
    }
    // A value as text, its objects' keys sorted (the signal sorts them).
    function key(v: var): string {
        if (v && typeof v === "object" && v.length !== undefined)
            return "[" + Array.from(v, x => key(x)).join(",") + "]";
        if (v && typeof v === "object")
            return "{" + Object.keys(v).sort().map(n => n + ":" + key(v[n])).join(",") + "}";
        return JSON.stringify(v);
    }
    function check(ok: bool, what: string): void {
        if (!ok)
            fails = fails.concat([what]);
    }
    function find(item: var, name: string): var {
        if (!item)
            return null;
        if (item.objectName === name)
            return item;
        for (const c of item.children ?? []) {
            const f = find(c, name);
            if (f)
                return f;
        }
        return null;
    }
    // The current row lies wholly inside the list's viewport.
    function currentInView(): bool {
        const i = rows.findIndex(r => r.id === Mail.current?.id);
        const d = list.itemAtIndex(i);
        return !!d && d.y + d.height > list.contentY && d.y + d.height <= list.contentY + list.height + 1;
    }

    // Each step runs after the one before had time to settle.
    property var steps: [() => {
            list = find(view, "mailList");
            check(!!list, "no mailList");
            if (!list)
                return;
            console.log("list: height " + list.height + ", contentHeight " + list.contentHeight + ", interactive " + list.interactive + ", wheel " + list.wheel.enabled);
            check(list.contentHeight > 2 * list.height, "the list is not longer than its view");
            mark = list.contentY;
            ev.mouseWheel(list, list.width / 2, list.height / 2, Qt.NoButton, Qt.NoModifier, 0, -360, -1);
        }, () => {
            console.log("wheel: contentY " + mark + " -> " + list.contentY);
            check(list.contentY > mark + 50, "the wheel did not scroll the list");
            list.contentY = 0;
            Mail.current = rows[0];
            for (let i = 0; i < 40; i++)
                view.key({
                    text: "j",
                    key: Qt.Key_J,
                    accepted: false
                });
        }, () => {
            console.log("j x40: current " + Mail.current?.id + ", contentY " + list.contentY);
            check(Mail.current?.id === rows[40].id, "j did not move to row 40");
            check(currentInView(), "j left the current row out of view");
            mark = list.contentY;
            // A click on a row in view opens it; a press-drag carries it.
            const d = list.itemAtIndex(38);
            ev.mouseClick(d, 100, d.height - 30, Qt.LeftButton, Qt.NoModifier, -1);
            check(Mail.current?.id === rows[38].id, "a click on a row did not open it");
            ev.mousePress(d, 100, d.height - 30, Qt.LeftButton, Qt.NoModifier, -1);
            for (let i = 1; i <= 6; i++)
                ev.mouseMove(d, 100 + i * 12, d.height - 30 - i * 20, -1, Qt.LeftButton, Qt.NoModifier);
        }, () => {
            check(MailMove.dragging, "a press-drag on a row did not start a move");
            check(Math.abs(list.contentY - mark) < 1, "a press-drag moved the list");
            const d = list.itemAtIndex(38);
            ev.mouseRelease(d, 172, d.height - 150, Qt.LeftButton, Qt.NoModifier, -1);
        }, () => {
            check(!MailMove.dragging, "the move did not end on release");
            const k = find(view, "mailKeys");
            ev.mouseMove(k, k.width / 2, k.height / 2, -1, Qt.NoButton, Qt.NoModifier);
        }, () => {
            check(Tips.text === "All keys (?)" && Tips.item !== null, "no tooltip on the keys button");
            ev.mouseClick(find(view, "mailKeys"), 5, 5, Qt.LeftButton, Qt.NoModifier, -1);
            check(view.sheetOpen, "the keys button did not open the sheet");
            view.key({
                text: "",
                key: Qt.Key_Escape,
                accepted: false
            });
            check(!view.sheetOpen, "Esc did not close the sheet");
            // The quick actions (M20): on a hovered row that isn't open,
            // with a selection elsewhere.
            list.contentY = 0;
            Mail.current = Mail.rows[2];
            MailMove.selected = [Mail.rows[4].id, Mail.rows[5].id];
            const d = list.itemAtIndex(6);
            ev.mouseMove(d, d.width / 2, d.height / 2, -1, Qt.NoButton, Qt.NoModifier);
        }, () => {
            const d = list.itemAtIndex(6);
            const star = find(d, "rowAction-star");
            check(!!star && star.visible, "no quick actions on the hovered row");
            check(!find(list.itemAtIndex(3), "rowAction-star")?.visible, "quick actions on a row that isn't hovered");
            const tips = {
                read: "Mark unread (u)",
                trash: "Move to trash (#)",
                archive: "Archive (e)",
                star: "Star (s)"
            };
            for (const n in tips) {
                const b = find(d, "rowAction-" + n);
                ev.mouseMove(b, b.width / 2, b.height / 2, -1, Qt.NoButton, Qt.NoModifier);
                check(Tips.item === b && Tips.text === tips[n], "the " + n + " tooltip says " + Tips.text);
            }
            const id = Mail.rows[6].id;
            sent = [];
            ev.mouseClick(star, star.width / 2, star.height / 2, Qt.LeftButton, Qt.NoModifier, -1);
            check(Mail.current?.id === Mail.rows[2].id, "a click on a quick action opened its row");
            check(MailMove.selected.length === 2 && !MailMove.isSelected(id), "a click on a quick action changed the selection");
            check(!MailMove.dragging, "a click on a quick action started a drag");
            check(Mail.rows[6].flagged === true && same(sent, [
                {
                    type: "mark",
                    ids: [id],
                    flagged: true
                }
            ]), "star sent " + JSON.stringify(sent));
            sent = [];
            // The rows came anew with the mark: the pointer's row again.
            const d2 = list.itemAtIndex(6);
            const s2 = find(d2, "rowAction-star");
            ev.mouseMove(d2, 40, d2.height / 2, -1, Qt.NoButton, Qt.NoModifier);
            ev.mouseMove(s2, s2.width / 2, s2.height / 2, -1, Qt.NoButton, Qt.NoModifier);
            check(Tips.text === "Unstar (s)" && s2.iconFilled, "a starred row's button is not Unstar, filled");
            const ar = find(d2, "rowAction-archive");
            ev.mouseMove(ar, ar.width / 2, ar.height / 2, -1, Qt.NoButton, Qt.NoModifier);
            ev.mouseClick(ar, ar.width / 2, ar.height / 2, Qt.LeftButton, Qt.NoModifier, -1);
            check(Mail.rows.every(r => r.id !== id) && same(sent, [
                {
                    type: "move",
                    ids: [id],
                    to: "archive",
                    whole: true
                }
            ]), "archive sent " + JSON.stringify(sent));
            check(Mail.current?.id === Mail.rows[2].id && MailMove.selected.length === 2, "archiving a row that isn't open moved the open one or the selection");
            // Each button on the open row sends what its key sends.
            const cur = list.itemAtIndex(2);
            ev.mouseMove(cur, cur.width / 2, cur.height / 2, -1, Qt.NoButton, Qt.NoModifier);
        }, () => {
            const pairs = [["read", "u"], ["star", "s"], ["trash", "#"], ["archive", "e"]];
            for (const [n, k] of pairs) {
                // A toggle's key runs twice: the button then starts where the key did.
                const twice = n === "read" || n === "star";
                const want = n === "read" ? [
                    {
                        type: "mark",
                        ids: [Mail.current.id],
                        read: !!Mail.live(Mail.current).unread
                    }
                ] : n === "star" ? [
                    {
                        type: "mark",
                        ids: [Mail.current.id],
                        flagged: !Mail.live(Mail.current).flagged
                    }
                ] : [
                    {
                        type: "move",
                        ids: Mail.threadIds(),
                        to: n
                    }
                ];
                sent = [];
                view.key({
                    text: k,
                    key: 0,
                    accepted: false
                });
                check(same(sent, want), "key " + k + " sent " + JSON.stringify(sent) + ", not " + JSON.stringify(want));
                if (twice)
                    view.key({
                        text: k,
                        key: 0,
                        accepted: false
                    });
                else
                    want[0].ids = Mail.threadIds();
                const row = list.itemAtIndex(Mail.rows.findIndex(r => r.id === Mail.current.id));
                ev.mouseMove(row, row.width / 2, row.height / 2, -1, Qt.NoButton, Qt.NoModifier);
                const b = find(row, "rowAction-" + n);
                sent = [];
                ev.mouseClick(b, b.width / 2, b.height / 2, Qt.LeftButton, Qt.NoModifier, -1);
                check(same(sent, want), "the " + n + " button sent " + JSON.stringify(sent) + ", not " + JSON.stringify(want));
            }
            // A key move shows the open row's actions, the pointer's row none.
            view.key({
                text: "j",
                key: Qt.Key_J,
                accepted: false
            });
            const open = list.itemAtIndex(Mail.rows.findIndex(r => r.id === Mail.current.id));
            check(find(open, "rowAction-star")?.visible === true, "j did not show the open row's actions");
            check(Mail.rows.every((r, i) => r.id === Mail.current.id || !find(list.itemAtIndex(i), "rowAction-star")?.visible), "another row shows its actions after j");
            // Its tint with them, at once (no fade trailing the buttons).
            check(find(open, "rowTint")?.visible === true, "j did not tint the open row at once");
            // A same-length list (a mark, a refresh) keeps the rows built.
            const first = list.itemAtIndex(0);
            Mail.rows = Mail.rows.map(r => Object.assign({}, r));
            check(list.itemAtIndex(0) === first, "a list of the same length built its rows again");
            // A held key loads no conversation it passes, only the last.
            threads = [];
            for (let i = 0; i < 5; i++)
                view.key({
                    text: "j",
                    key: Qt.Key_J,
                    accepted: false
                });
            check(threads.length === 0, "a held j loaded " + threads.length + " conversations on the way");
        }, () => {
            check(threads.length === 1 && threads[0] === Mail.current.thread, "the conversation j rested on did not load: " + JSON.stringify(threads));
            console.log(fails.length === 0 ? "GALLERY OK list" : "GALLERY FAIL list: " + fails.join("; "));
            Qt.quit();
        }]
    property int step: 0

    Component.onCompleted: {
        MailLink.live = false;
        ThemeFile.fake = {
            style: Quickshell.env("GALLERY_STYLE") || "flat",
            font: "rubik"
        };
        MailLink.state = {
            accounts: Fake.accounts.filter(a => a.name === "Personal"),
            unread: 0,
            sharing: false,
            prefs: ({
                    sidebar: "open"
                }),
            window: ({
                    sidebar: "open",
                    rail_below: 1100
                }),
            html: ({
                    look: "adapted",
                    dim_images: false
                }),
            views: [],
            keys: ({})
        };
        Mail.views = Fake.views;
        Mail.mailboxes = Fake.mailboxes.filter(b => b.account === "Personal");
        Mail.view = "unified:inbox";
        Mail.rows = rows;
        Mail.total = rows.length;
        Mail.loading = false;
        Mail.current = rows[0];
        Mail.messages = Fake.thread;
    }

    TestEvent {
        id: ev
    }
    Connections {
        target: MailLink
        function onRequested(obj) {
            if (obj.type === "mark" || obj.type === "move")
                root.sent = root.sent.concat([obj]);
            if (obj.type === "thread")
                root.threads = root.threads.concat([obj.thread]);
        }
    }

    Timer {
        interval: 700
        running: true
        repeat: true
        onTriggered: {
            if (root.step >= root.steps.length)
                return;
            root.steps[root.step]();
            root.step += 1;
        }
    }

    FloatingWindow {
        implicitWidth: 1280
        implicitHeight: 800
        color: Theme.surface

        MailView {
            id: view
            anchors.fill: parent
        }
    }
}
