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
// its tooltip and opens the sheet (MB1a). Prints
// "GALLERY OK list" or "GALLERY FAIL list: …".
ShellRoot {
    id: root

    readonly property var rows: Array.from({
        length: 200
    }, (_, i) => Fake.row(1000 + i, "Personal", "Sender " + i, "s" + i + "@example.org", "Subject " + i, "Snippet " + i, Fake.rows[0].date - i * 3600))
    property var list: null
    property var fails: []
    property real mark: 0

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
