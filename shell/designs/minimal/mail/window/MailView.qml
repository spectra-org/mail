import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."
import "../accounts"
import "sidebar"

// The window's content (MW1): the sidebar (or its rail), the list and the
// conversation; Add account and Settings take the two right panes. A
// narrow window shows the list or the conversation (Esc back). Keyboard
// first: j k move, Enter/o open, e archive, # delete, ! spam, s star,
// u unread, r a f reply/all/forward, c compose, / search, b sidebar,
// O original look, g sync.
FocusScope {
    id: root

    property var now: new Date()
    readonly property bool narrow: width < MailLook.narrow
    // The sidebar: what `b` left, else the config's start (rail below its width).
    readonly property string sidebarPref: Mail.prefs.sidebar ?? ""
    readonly property bool rail: sidebarPref !== "" ? sidebarPref === "rail" : (Mail.state.window?.sidebar === "rail" || width < (Mail.state.window?.rail_below ?? 1100))
    property bool reading: false
    readonly property alias reader: reader
    readonly property Item accountsPage: accounts.item
    // The accounts page: asked for, or no account yet (its add steps).
    readonly property bool accountsShown: Mail.page === "accounts" || (MailLink.connected || !MailLink.live) && (MailLink.state.accounts ?? []).length === 0

    function toggleSidebar(): void {
        Mail.setPref("sidebar", rail ? "open" : "rail");
    }

    function key(e: var): void {
        const ids = Mail.current ? Mail.threadIds() : [];
        const t = e.text;
        if (root.accountsShown) {
            if (e.key === Qt.Key_Escape && Mail.page !== "")
                Mail.page = "";
            return;
        }
        if (e.key === Qt.Key_Escape && MailFiles.preview !== null) {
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
        } else if (t === "e" && ids.length) {
            Mail.moveTo(ids, "archive");
        } else if (t === "#" && ids.length) {
            Mail.moveTo(ids, "trash");
        } else if (t === "!" && ids.length) {
            Mail.moveTo(ids, "spam");
        } else if (t === "s" && Mail.current) {
            Mail.mark([Mail.current.id], undefined, !Mail.current.flagged);
        } else if (t === "u" && Mail.current) {
            Mail.mark([Mail.current.id], !!Mail.current.unread, undefined);
        } else if ((t === "r" || t === "a" || t === "f") && Mail.current) {
            root.reading = true;
            reader.reply(t === "r" ? "reply" : t === "a" ? "all" : "forward");
        } else if (t === "O" && reader.last) {
            Mail.original(reader.last.from_addr, reader.last.body?.look !== "original");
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

    // The full sidebar or its rail (b).
    Loader {
        id: side
        width: root.rail ? MailLook.rail : MailLook.sidebar
        height: root.height - foot.height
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
        height: root.height - foot.height

        MailList {
            id: list
            visible: !root.accountsShown && (!root.narrow || !root.reading)
            width: root.narrow ? panes.width : (root.rail ? MailLook.listRail : MailLook.list)
            height: parent.height
            now: root.now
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

    StatusLine {
        id: foot
        anchors.bottom: parent.bottom
        width: root.width
    }

    MoveToast {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: foot.top
        anchors.bottomMargin: Look.space.md
    }

    DragGhost {}

    ImagePreview {
        anchors.fill: parent
    }
}
