import Quickshell
import QtQuick
import QtTest
import "shell/core"
import "shell/modules/mail"
import "shell/designs/minimal"
import "shell/designs/minimal/mail/window"
import "fake.js" as Fake

// The To field's chips under real keys (M22 RC1), off-screen (render.sh
// with GALLERY_ENTRY=chips-probe.qml): a draft opens as chips; a comma,
// Enter and Tab make one; Backspace selects the last, again removes it;
// Left/Right move the selection, Esc types again; a pasted list makes one
// each; an invalid one blocks Send; the draft stays "Name <addr>" text.
// Prints "GALLERY OK chips" or "GALLERY FAIL chips: …".
ShellRoot {
    id: root

    property var fails: []
    property var compose: null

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
    function same(a: var, b: var): bool {
        return JSON.stringify(a) === JSON.stringify(b);
    }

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
            prefs: ({}),
            window: ({}),
            html: ({}),
            views: [],
            keys: ({})
        };
        MailPeople.who = {
            "maya@example.org": {
                id: "me/contacts/maya.vcf",
                name: "Maya Lindqvist",
                photo: ""
            },
            "sam@example.org": null
        };
        Mail.draft = {
            to: ["M. Lindqvist <maya@example.org>", "sam@example.org"],
            subject: "Hello"
        };
        compose = composer.createObject(root);
        run.start();
    }

    Timer {
        id: run
        interval: 700
        onTriggered: {
            const ev = root.compose.events;
            const to = root.find(root.compose.contentItem, i => typeof i.take === "function" && i.placeholder === "To");
            const send = root.find(root.compose.contentItem, i => i.text === "Send" && typeof i.clicked === "function");
            const key = (k, n) => {
                for (let i = 0; i < (n ?? 1); i++)
                    ev.keyClick(k, Qt.NoModifier, -1);
            };
            const type = s => ev.keyClickChar(s, Qt.NoModifier, -1);
            to.forceActiveFocus();

            root.check(root.same(to.chips, ["M. Lindqvist <maya@example.org>", "sam@example.org"]), "the draft did not open as two chips: " + JSON.stringify(to.chips));
            root.check(to.chipAt(0)?.kind === "contact" && to.chipAt(0)?.shown === "Maya Lindqvist", "the contact's chip: " + to.chipAt(0)?.kind + " " + to.chipAt(0)?.shown);
            root.check(to.chipAt(1)?.kind === "stranger", "the stranger's chip: " + to.chipAt(1)?.kind);

            for (const c of "ada@x.org,")
                type(c);
            root.check(to.chips.length === 3 && to.typing === "", "a comma did not make a chip: " + JSON.stringify(to.chips) + " typing '" + to.typing + "'");
            root.check(to.text === "M. Lindqvist <maya@example.org>, sam@example.org, ada@x.org, ", "the text is not the plain list: " + to.text);

            key(Qt.Key_Backspace);
            root.check(to.selected === 2 && to.chips.length === 3, "Backspace did not select the last chip: " + to.selected);
            key(Qt.Key_Backspace);
            root.check(to.chips.length === 2 && to.selected === -1, "the second Backspace did not remove it: " + JSON.stringify(to.chips));

            key(Qt.Key_Left);
            root.check(to.selected === 1, "Left did not select the last chip: " + to.selected);
            key(Qt.Key_Left);
            root.check(to.selected === 0, "Left did not move the selection: " + to.selected);
            key(Qt.Key_Right, 2);
            root.check(to.selected === -1, "Right past the last did not return to typing: " + to.selected);
            key(Qt.Key_Backspace);
            key(Qt.Key_Escape);
            root.check(to.selected === -1 && root.compose.visible, "Esc did not return to typing (or closed the window)");
            key(Qt.Key_Backspace);
            key(Qt.Key_Delete);
            root.check(root.same(to.chips, ["M. Lindqvist <maya@example.org>"]), "Delete did not remove the selected chip: " + JSON.stringify(to.chips));

            to.paste('Ana <ana@x.org>; "Lindqvist, Maya" <m@x.org>\nb@y.org c@z.org');
            root.check(to.chips.length === 5, "a pasted list did not make four chips: " + JSON.stringify(to.chips));
            root.check(to.addresses.indexOf('"Lindqvist, Maya" <m@x.org>') >= 0, "a quoted name with a comma was split: " + JSON.stringify(to.addresses));

            for (const c of "x@y.org")
                type(c);
            key(Qt.Key_Return);
            root.check(to.chips.length === 6 && to.typing === "", "Enter did not make a chip");

            for (const c of "bob@studio,")
                type(c);
            root.check(root.compose.invalid.length === 1 && !send.enabled, "an invalid address did not block Send: " + JSON.stringify(root.compose.invalid) + " enabled " + send.enabled);
            root.check(to.chipAt(6)?.kind === "invalid", "the invalid chip: " + to.chipAt(6)?.kind);
            root.compose.send();
            root.check(!root.compose.sending && root.compose.error.indexOf("Not an address") === 0, "send went on with an invalid address: " + root.compose.error);
            key(Qt.Key_Backspace, 2);
            root.check(root.compose.invalid.length === 0 && send.enabled, "Send stayed blocked after removing it");

            for (const c of "ana@exa")
                type(c);
            root.check(root.compose.invalid.length === 0 && send.enabled, "typing a half address greyed Send: " + JSON.stringify(root.compose.invalid));
            root.compose.send();
            root.check(!root.compose.sending && root.compose.error === "Not an address: ana@exa" && to.typing === "", "Send did not refuse the pending half address: '" + root.compose.error + "' typing '" + to.typing + "'");
            key(Qt.Key_Backspace, 2);
            root.check(root.compose.invalid.length === 0 && send.enabled, "Send stayed blocked after removing the pending chip");
            for (const c of "ana@example.org")
                type(c);
            root.check(send.enabled, "typing a valid address greyed Send");
            root.compose.send();
            root.check(to.chips.indexOf("ana@example.org") >= 0 && root.compose.error.indexOf("Not an address") !== 0, "a valid pending address was not committed and sent: '" + root.compose.error + "'");
            root.compose.sending = false;
            root.compose.error = "";

            const d = root.compose.draft();
            root.check(root.same(d.to, ["M. Lindqvist <maya@example.org>", "Ana <ana@x.org>", '"Lindqvist, Maya" <m@x.org>', "b@y.org", "c@z.org", "x@y.org", "ana@example.org"]), "the draft's To is not the plain list: " + JSON.stringify(d.to));

            for (const c of "t@u.org")
                type(c);
            key(Qt.Key_Tab);
            root.check(to.chips.length === 8, "Tab did not make a chip");
            root.check(!to.focused, "Tab stayed in the field");

            console.log(root.fails.length === 0 ? "GALLERY OK chips" : "GALLERY FAIL chips: " + root.fails.join("; "));
            Qt.quit();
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
}
