import Quickshell
import QtQuick
import "../../modules/mail"
import "mail/window"

// The mail app process's design root: the Mail window and the compose
// window. First makes sure it is the only app (MailApp.link.claim(): an
// older one is raised and this one quits). Closing hides the window and
// keeps its state, so reopening is instant.
Scope {
    id: root

    property bool mine: false
    readonly property bool open: MailApp.openOn !== ""
    property bool made: false
    property string lastOn: ""

    Connections {
        target: MailApp.link
        function onClaimed() {
            root.mine = true;
        }
    }
    Connections {
        target: MailApp
        function onComposeAsked() {
            Mail.compose(null);
        }
    }

    LazyLoader {
        active: root.mine && root.made
        MailWindow {
            open: root.open
            screen: Quickshell.screens.find(s => s.name === root.lastOn) ?? Quickshell.screens[0]
        }
    }
    LazyLoader {
        active: root.mine && Mail.composing
        ComposeWindow {}
    }

    onOpenChanged: {
        if (open) {
            lastOn = MailApp.openOn;
            made = true;
        }
    }
    Component.onCompleted: {
        MailProbe.at("qml");
        made = open;
        lastOn = MailApp.openOn;
        MailApp.link.claim();
    }
}
