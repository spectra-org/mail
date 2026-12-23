import Quickshell
import QtQuick
import QtTest
import "shell/core"
import "shell/modules/mail"
import "shell/designs/minimal"
import "shell/designs/minimal/mail/window"
import "fake.js" as Fake
import "people.js" as People

// The contact card (M19 CC1), off-screen (render.sh with
// GALLERY_ENTRY=card-probe.qml): a press on the sender's name opens it,
// it stays inside the window at the right edge, a contact's and a
// stranger's actions are the right ones and do what they say (Write
// composes, Mail from searches every address, Add asks the service), Esc
// and a press outside close it, it never opens while sharing, and without
// Contacts only Write, Copy and Mail from show. Prints "GALLERY OK card (…)"
// or "GALLERY FAIL card: …".
ShellRoot {
    id: root

    property var fails: []
    readonly property var d: People.data(Fake.rows, n => "")
    // What each card offered, for the OK line.
    property var seen: []

    function check(ok: bool, what: string): void {
        if (!ok)
            fails = fails.concat([what]);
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
    function shown(item: var): bool {
        for (let i = item; i; i = i.parent)
            if (!i.visible)
                return false;
        return true;
    }
    function card(): var {
        return find(win.contentItem, i => i.box !== undefined && i.p !== undefined);
    }
    // The card's visible buttons and links, by their text.
    function actions(): var {
        const out = [];
        const walk = item => {
            for (const c of item.children ?? []) {
                if (typeof c.text === "string" && (typeof c.clicked === "function" || c.text === "Open in Contacts") && shown(c))
                    out.push(c.text);
                walk(c);
            }
        };
        walk(card().box);
        return out;
    }
    function press(text: string): void {
        const b = find(card().box, i => i.text === text && typeof i.clicked === "function" && shown(i));
        check(b !== null, "no " + text + " button");
        b?.clicked();
    }
    function senderLabel(): var {
        return find(win.contentItem, i => i.full !== undefined && typeof i.text === "string" && i.text.indexOf("Lindqvist") >= 0 && shown(i));
    }

    property var steps: [() => {
            // A press on the sender's name: the card, below it, inside the window.
            const s = senderLabel();
            check(s !== null, "no sender name in the conversation");
            ev.mouseClick(s, 4, s.height / 2, Qt.LeftButton, Qt.NoModifier, -1);
        }, () => {
            check(MailPeople.open && shown(card()), "a press on the name did not open the card");
            check(MailPeople.address === "maya@nordlicht.example", "the card is of " + MailPeople.address);
            MailPeople.person = root.d.maya;
        }, () => {
            const a = actions();
            seen = seen.concat(["contact: " + a.join(", ")]);
            check(["Write", "Copy", "Mail from", "Open in Contacts"].every(x => a.indexOf(x) >= 0), "a contact's actions: " + a);
            check(a.indexOf("Add to contacts") < 0, "Add on a contact");
            const b = card().box;
            check(b.x >= 0 && b.x + b.width <= win.width && b.y >= 0 && b.y + b.height <= win.height, "the card leaves the window");
            press("Mail from");
            check(!MailPeople.open, "Mail from left the card open");
            check(Mail.query === "from:maya@nordlicht.example from:maya.l@mailbox.example", "Mail from searched " + Mail.query);
            // At the window's right edge it stays inside.
            MailPeople.show("x@y.example", "Far Right", rightEdge);
        }, () => {
            const b = card().box;
            check(b.x + b.width <= win.width && b.y + b.height <= win.height, "at the edge the card leaves the window: " + b.x + "," + b.y);
            ev.keyClick(Qt.Key_Escape, Qt.NoModifier, -1);
            check(!MailPeople.open, "Esc did not close the card");
            // A stranger: Add first; Write composes to the address.
            MailPeople.show("elena.rossi@verein.example", "Elena Rossi", rightEdge);
        }, () => {
            const a = actions();
            seen = seen.concat(["stranger: " + a.join(", ")]);
            check(["Add to contacts", "Add to existing\u2026", "Write", "Copy", "Mail from"].every(x => a.indexOf(x) >= 0), "a stranger's actions: " + a);
            check(a.indexOf("Open in Contacts") < 0, "Open in Contacts for a stranger");
            press("Write");
            check(Mail.composing && (Mail.draft?.to ?? [])[0] === "elena.rossi@verein.example", "Write did not compose to the address");
            Mail.composing = false;
            MailPeople.show("elena.rossi@verein.example", "Elena Rossi", rightEdge);
        }, () => {
            // A press outside closes it.
            ev.mouseClick(win.contentItem, 20, win.height - 20, Qt.LeftButton, Qt.NoModifier, -1);
            check(!MailPeople.open, "a press outside did not close the card");
            MailPeople.show("elena.rossi@verein.example", "Elena Rossi", rightEdge);
            press("Add to contacts");
            check(!MailPeople.open, "Add left the card open");
            // No service here: the add fails and says so.
            check(MailPeople.error !== "", "a failed add said nothing");
            // Without Contacts: Write, Copy and Mail from only.
            MailLink.state = Object.assign({}, MailLink.state, {
                contacts: false
            });
            MailPeople.show("elena.rossi@verein.example", "Elena Rossi", rightEdge);
        }, () => {
            const a = actions();
            seen = seen.concat(["without Contacts: " + a.join(", ")]);
            check(a.length === 3 && ["Write", "Copy", "Mail from"].every(x => a.indexOf(x) >= 0), "without Contacts: " + a);
            MailPeople.close();
            MailLink.state = Object.assign({}, MailLink.state, {
                sharing: true
            });
            MailPeople.show("elena.rossi@verein.example", "Elena Rossi", rightEdge);
            check(!MailPeople.open, "the card opened while sharing");
            console.log(fails.length === 0 ? "GALLERY OK card (" + seen.join("; ") + ")" : "GALLERY FAIL card: " + fails.join("; "));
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
            contacts: true,
            prefs: ({
                    sidebar: "open"
                }),
            window: ({}),
            html: ({}),
            views: [],
            keys: ({})
        };
        Mail.rows = d.rows;
        Mail.current = d.rows[0];
        Mail.messages = d.thread;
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

    FloatingWindow {
        id: win
        implicitWidth: 1280
        implicitHeight: 800
        color: Theme.surface

        MailView {
            anchors.fill: parent
            focus: true
        }
        // A name at the window's bottom right corner.
        Item {
            id: rightEdge
            x: parent.width - 30
            y: parent.height - 30
            width: 20
            height: 16
        }
        TestEvent {
            id: ev
        }
    }
}
