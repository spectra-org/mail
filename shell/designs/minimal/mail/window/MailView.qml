import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."
import "recipients"
import "../accounts"
import "sidebar"
import "../../../../modules/mail/keys.js" as MailKeys

// The window's content (MW1): the sidebar (or its rail), the list and the
// conversation; Add account and Settings take the two right panes. A
// narrow window shows the list or the conversation (Esc back). Keyboard
// first: j k move, Enter/o open, e archive, # delete, ! spam, s star,
// u unread, r a f reply/all/forward, c compose, / search, b sidebar,
// O original look, g sync, ? the keys (MB1a: no footer; the keys in
// tooltips and the sheet, sync news in the sidebar foot).
FocusScope {
    id: root

    property var now: new Date()
    readonly property bool narrow: width < MailLook.narrow
    // The sidebar: what `b` left, else the config's start (rail below its width).
    readonly property string sidebarPref: Mail.prefs.sidebar ?? ""
    readonly property bool rail: sidebarPref !== "" ? sidebarPref === "rail" : (Mail.state.window?.sidebar === "rail" || width < (Mail.state.window?.rail_below ?? 1100))
    // What the window's own buttons take at the top right (0 without them).
    readonly property real controlsInset: controls.shown ? controls.width + Look.space.md : 0
    property bool reading: false
    property bool sheetOpen: false
    readonly property alias reader: reader
    readonly property Item accountsPage: accounts.item
    // The accounts page: asked for, or no account yet (its add steps).
    readonly property bool accountsShown: Mail.page === "accounts" || (MailLink.connected || !MailLink.live) && (MailLink.state.accounts ?? []).length === 0

    Component.onCompleted: MailProbe.at("view")

    function toggleSidebar(): void {
        Mail.setPref("sidebar", rail ? "open" : "rail");
    }

    function key(e: var): void {
        const t = e.text;
        const k = a => MailKeys.key(a, Mail.state.keys);
        if (root.accountsShown) {
            if (e.key === Qt.Key_Escape && Mail.page !== "")
                Mail.page = "";
            return;
        }
        if (e.key === Qt.Key_Escape && MailPeople.open) {
            MailPeople.close();
        } else if (t === "?" || e.key === Qt.Key_Escape && root.sheetOpen) {
            root.sheetOpen = !root.sheetOpen;
        } else if (e.key === Qt.Key_Escape && MailFiles.preview !== null) {
            MailFiles.preview = null;
        } else if (e.key === Qt.Key_Escape && MailMove.selected.length > 0) {
            MailMove.clear();
        } else if (t === "z" && MailMove.undoable) {
            MailMove.undo();
        } else if (e.key === Qt.Key_Escape && root.narrow && root.reading) {
            root.reading = false;
        } else if (t === "j" || e.key === Qt.Key_Down) {
            list.step(1);
        } else if (t === "k" || e.key === Qt.Key_Up) {
            list.step(-1);
        } else if (t === "o" || e.key === Qt.Key_Return || e.key === Qt.Key_Enter) {
            if (!Mail.current)
                list.step(1);
            root.reading = true;
        } else if (Mail.current && (t === k("archive") || t === k("trash") || t === k("spam"))) {
            Mail.moveRow(Mail.current, t === k("archive") ? "archive" : t === k("trash") ? "trash" : "spam");
        } else if (e.key === Qt.Key_Escape && MailLabels.picking) {
            MailLabels.picking = false;
        } else if (t === "l" && Mail.current && MailLabels.of(Mail.current.account).length > 0) {
            MailLabels.picking = true;
        } else if (t === k("star") && Mail.current) {
            Mail.toggleStar(Mail.current);
        } else if (t === k("unread") && Mail.current) {
            Mail.toggleRead(Mail.current);
        } else if ((t === "r" || t === "a" || t === "f") && Mail.current) {
            root.reading = true;
            reader.reply(t === "r" ? "reply" : t === "a" ? "all" : "forward");
        } else if (t === "O" && reader.last) {
            Mail.toggleLook(reader.last);
        } else if (t === "c") {
            Mail.compose(null);
        } else if (t === "/") {
            list.searchField.forceActiveFocus();
        } else if (t === "b") {
            root.toggleSidebar();
        } else if (t === "g") {
            Mail.sync();
        } else {
            return;
        }
        e.accepted = true;
    }

    focus: true
    Keys.onPressed: e => key(e)

    Timer {
        interval: 60000
        running: true
        repeat: true
        onTriggered: root.now = new Date()
    }

    // The header's empty space moves the window when the desktop draws no
    // title bar; the buttons end it.
    WindowDragArea {
        width: root.width
        height: Look.space.md + Look.control.md
    }

    // The full sidebar or its rail (b).
    Loader {
        id: side
        width: root.rail ? MailLook.rail : MailLook.sidebar
        height: root.height
        sourceComponent: root.rail ? railC : sideC
    }
    Component {
        id: railC
        Rail {
            overlay: root
            onToggle: root.toggleSidebar()
        }
    }
    Component {
        id: sideC
        Sidebar {
            onToggle: root.toggleSidebar()
        }
    }

    Item {
        id: panes
        anchors.left: side.right
        anchors.right: parent.right
        height: root.height

        MailList {
            id: list
            visible: !root.accountsShown && (!root.narrow || !root.reading)
            width: root.narrow ? panes.width : (root.rail ? MailLook.listRail : MailLook.list)
            inset: root.narrow ? root.controlsInset : 0
            height: parent.height
            now: root.now
            onKeysAsked: root.sheetOpen = true
        }
        Rectangle {
            visible: !root.narrow && !root.accountsShown
            x: list.width
            width: 1
            height: parent.height
            color: Theme.surfaceContainerHigh
        }
        Reader {
            id: reader
            visible: !root.accountsShown && (!root.narrow || root.reading)
            x: root.narrow ? 0 : list.width + 1
            width: panes.width - x
            height: parent.height
            back: root.narrow
            inset: root.controlsInset
            onBacked: root.reading = false
        }
        Loader {
            id: accounts
            active: root.accountsShown
            anchors.fill: parent
            anchors.margins: Look.space.md
            sourceComponent: MailAccountsPage {}
        }
    }

    Item {
        x: root.width - MailLook.pad - controls.width
        y: Look.space.md
        height: Look.control.md
        width: controls.width
        WindowControls {
            id: controls
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    MoveToast {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Look.space.md
    }
    // Add to contacts' Undo (M19 CA1), above a move's.
    PersonToast {
        visible: MailPeople.place === "view" && (MailPeople.added !== null || MailPeople.error !== "")
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Look.space.md + (MailMove.toast !== "" ? Look.control.md + Look.space.sm : 0)
    }

    // A sender's or recipient's contact card (M19 CC1).
    ContactCard {
        anchors.fill: parent
    }

    DragGhost {}

    ImagePreview {
        anchors.fill: parent
    }

    // `?`: every key.
    KeysOverlay {
        anchors.fill: parent
        visible: root.sheetOpen
        groups: MailKeys.sheet(Mail.state.keys)
        onClosed: root.sheetOpen = false
    }

    TipLayer {
        anchors.fill: parent
    }
    ChipTip {
        anchors.fill: parent
    }
}
