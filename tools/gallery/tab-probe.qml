import Quickshell
import QtQuick
import QtTest
import "shell/core"
import "shell/modules/mail"
import "shell/designs/minimal"
import "shell/designs/minimal/mail/window"
import "fake.js" as Fake

// Tab through compose, off-screen (render.sh with GALLERY_ENTRY=tab-probe.qml):
// real Tab and Shift+Tab key events through the compose window and the
// inline reply, the focus chain printed. Tab from every field reaches the
// text, Shift+Tab comes back; Tab on a shown completion takes it and the
// next Tab moves on. Prints "GALLERY OK tab" or "GALLERY FAIL tab: …".
ShellRoot {
    id: root

    property var fails: []
    property var compose: null

    function check(ok: bool, what: string): void {
        if (!ok)
            fails = fails.concat([what]);
    }
    // What has the keyboard: the nearest named item above the focus.
    function focusName(win: var): string {
        for (let i = win.contentItem.Window.activeFocusItem; i; i = i.parent) {
            if (i.objectName)
                return i.objectName;
            if (typeof i.placeholder === "string" && i.placeholder !== "")
                return i.placeholder;
            if (typeof i.Accessible?.name === "string" && i.Accessible.name !== "")
                return i.Accessible.name.split(" ")[0];
        }
        return win.contentItem.Window.activeFocusItem ? "(unnamed)" : "(none)";
    }
    function find(item: var, test: var): var {
        if (!item)
            return null;
        if (test(item))
            return item;
        for (const c of item.children ?? []) {
            const f = find(c, test);
            if (f)
                return f;
        }
        return null;
    }
    function field(win: var, placeholder: string): var {
        return find(win.contentItem, i => typeof i.take === "function" && i.placeholder === placeholder);
    }
    // Presses Tab (or Shift+Tab) n times, returns the names it went through.
    function walk(win: var, ev: var, n: int, back: bool): var {
        const out = [focusName(win)];
        for (let i = 0; i < n; i++) {
            if (back)
                ev.keyClick(Qt.Key_Backtab, Qt.ShiftModifier, -1);
            else
                ev.keyClick(Qt.Key_Tab, Qt.NoModifier, -1);
            out.push(focusName(win));
        }
        return out;
    }
    // Tab from `start` reaches `body` and Shift+Tab from the body goes back.
    function tabs(what: string, win: var, ev: var, start: var, body: string, before: string): void {
        start.forceActiveFocus();
        const fwd = walk(win, ev, 6, false);
        console.log(what + " Tab: " + fwd.join(" > "));
        check(fwd.indexOf(body) > 0, what + ": Tab never reached the text (" + fwd.join(" > ") + ")");
        find(win.contentItem, i => i.objectName === body)?.forceActiveFocus();
        const back = walk(win, ev, 1, true);
        console.log(what + " Shift+Tab: " + back.join(" > "));
        check(back[1] === before, what + ": Shift+Tab from the text went to " + back[1] + ", not " + before);
    }
    // Tab on a shown completion takes it; the next Tab leaves the field.
    function completes(what: string, win: var, ev: var, f: var): void {
        f.forceActiveFocus();
        f.text = "";
        ev.keyClick(Qt.Key_A, Qt.NoModifier, -1);
        f.found = [
            {
                kind: "seen",
                name: "Ada",
                address: "ada@example.org"
            }
        ];
        ev.keyClick(Qt.Key_Tab, Qt.NoModifier, -1);
        console.log(what + " completion Tab: text '" + f.text + "', focus " + focusName(win));
        check(f.text === "Ada <ada@example.org>, ", what + ": Tab did not take the completion");
        check(focusName(win) === "To", what + ": Tab on a completion left the field");
        ev.keyClick(Qt.Key_Tab, Qt.NoModifier, -1);
        console.log(what + " second Tab: focus " + focusName(win));
        check(focusName(win) !== "To", what + ": the second Tab stayed in the field");
    }

    property var steps: [() => {
            compose = composer.createObject(root);
        }, () => {
            const ev = compose.events;
            tabs("compose", compose, ev, find(compose.contentItem, i => typeof i.picked === "function" && i.identity !== undefined).children[0], "composeBody", "Subject");
            const to = field(compose, "To");
            tabs("compose from To", compose, ev, to, "composeBody", "Subject");
            completes("compose", compose, ev, to);
            compose.copies = true;
        }, () => {
            const ev = compose.events;
            tabs("compose with Cc", compose, ev, field(compose, "Cc"), "composeBody", "Subject");
            compose.visible = false;
            replyWin.visible = true;
        }, () => {
            const to = field(replyWin, "To");
            tabs("reply", replyWin, replyEv, to, "replyBody", "To");
            completes("reply", replyWin, replyEv, to);
            console.log(fails.length === 0 ? "GALLERY OK tab" : "GALLERY FAIL tab: " + fails.join("; "));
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
            accounts: Fake.accounts,
            unread: 0,
            sharing: false,
            prefs: ({}),
            window: ({}),
            html: ({}),
            views: [],
            keys: ({})
        };
        Mail.draft = {
            to: ["sam@example.org"],
            subject: "Hello"
        };
    }

    Timer {
        interval: 700
        running: true
        repeat: true
        onTriggered: {
            if (root.step >= root.steps.length)
                return;
            root.step += 1;
            root.steps[root.step - 1]();
        }
    }

    Component {
        id: composer
        ComposeWindow {
            readonly property var events: ev
            Item {
                TestEvent {
                    id: ev
                }
            }
        }
    }

    FloatingWindow {
        id: replyWin
        visible: false
        implicitWidth: 800
        implicitHeight: 600
        color: Theme.surface

        TestEvent {
            id: replyEv
        }
        ReplyBox {
            width: parent.width
            mode: "reply"
            message: ({
                    id: "m1",
                    account: Fake.accounts[0].name,
                    from_name: "Ada",
                    from_addr: "ada@example.org",
                    to: [Fake.accounts[0].address]
                })
        }
    }
}
