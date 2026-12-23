import QtQuick
import QtTest
import "shell/core"
import "shell/modules/mail"
import "shell/designs/minimal"
import "shell/designs/minimal/blocks"
import "shell/designs/minimal/mail/window"
import "shell/designs/minimal/mail/window/recipients"
import "fake.js" as Fake
import "people.js" as People

// One RC1 state of the compose window's To field (M22) for shell.qml:
// every kind at rest, typing with the popup, the last chip selected, the
// tooltip of a contact and of a stranger, a long list wrapped and folded,
// sharing. The page sets the field's text and focus; the chips are the
// field's own.
Item {
    id: page

    property string name: ""
    readonly property var d: People.chips(n => Qt.resolvedUrl("photos/" + n + ".svg").toString().replace("file://", ""))

    Column {
        x: 24
        y: 24
        width: parent.width - 48
        spacing: Look.space.sm
        AddressField {
            id: to
            width: parent.width
            placeholder: "To"
        }
        Field {
            id: subject
            width: parent.width
            icon: "subject"
            placeholder: "Subject"
            text: "Flyer for the street party"
        }
    }
    ChipTip {
        anchors.fill: parent
    }
    TestEvent {
        id: ev
    }

    Timer {
        running: page.name !== ""
        interval: 100
        onTriggered: {
            const n = page.name;
            const focused = ["ComposeChips", "ComposeChipsTyping", "ComposeChipsSelected", "ComposeChipsWrap"].indexOf(n) >= 0;
            if (focused)
                to.forceActiveFocus();
            else
                subject.forceActiveFocus();
            const list = n === "ComposeChips" ? page.d.kinds : n === "ComposeChipsTyping" ? page.d.two : n.startsWith("ComposeChipsWrap") || n === "ComposeChipsFolded" ? page.d.many : page.d.three;
            to.text = list.join(", ");
            if (n === "ComposeChipsTyping") {
                ev.keyClick(Qt.Key_M, Qt.NoModifier, -1);
                ev.keyClick(Qt.Key_A, Qt.NoModifier, -1);
            }
            if (n === "ComposeChips" || n === "ComposeChipsSharing")
                to.groups = [page.d.group];
            if (n === "ComposeChipsSelected")
                to.selected = 2;
            later.start();
        }
    }
    // After the field's own lookup and layout.
    Timer {
        id: later
        interval: 400
        onTriggered: {
            const n = page.name;
            if (n === "ComposeChipsTyping")
                to.found = Fake.contactCompletions(p => Qt.resolvedUrl("photos/" + p + ".svg").toString().replace("file://", ""));
            if (n.startsWith("ComposeChipsTip")) {
                const c = to.chipAt(n === "ComposeChipsTip" ? 0 : 2);
                ev.mouseMove(c, c.width / 2, c.height / 2, -1, Qt.NoButton, Qt.NoModifier);
            }
        }
    }
}
