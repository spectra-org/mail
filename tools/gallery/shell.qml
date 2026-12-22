import Quickshell
import QtQuick
import "shell/core"
import "shell/modules/mail"
import "shell/designs/minimal"
import "shell/designs/minimal/mail/window"
import "fake.js" as Fake

// The Mail window off-screen with fake data (render.sh): one picture per
// state of the mockups (MW1 with its rail, MR1, MC1/MC2, add account,
// M9's HTML looks), each written as a PNG.
ShellRoot {
    id: root

    readonly property string out: Quickshell.env("GALLERY_OUT") || "."
    readonly property string style: Quickshell.env("GALLERY_STYLE") || "filled"
    readonly property var all: ["MailWindow", "MailRail", "MailNarrow", "MailReply", "MailSharing", "MailEmpty", "MailAdd", "MailSettings", "MailFrom", "HtmlAdapted", "HtmlOriginal"]
    readonly property var pages: {
        const want = (Quickshell.env("GALLERY_PAGES") || "").split(",").filter(p => p !== "");
        return want.length === 0 ? all : want;
    }
    property int index: -1
    property string shown: "view"

    function state(extra: var): var {
        return Object.assign({
            accounts: Fake.accounts,
            unread: 5,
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
        }, extra ?? {});
    }

    function reset(): void {
        MailLink.live = false;
        MailLink.state = state();
        Mail.views = Fake.views;
        Mail.mailboxes = Fake.mailboxes;
        Mail.view = "unified:inbox";
        Mail.query = "";
        Mail.rows = Fake.rows;
        Mail.total = Fake.rows.length;
        Mail.loading = false;
        Mail.error = "";
        Mail.page = "";
        Mail.folded = {
            Personal: false
        };
        Mail.current = null;
        Mail.current = Fake.rows[1];
        Mail.messages = Fake.thread;
        shown = "view";
    }

    function setUp(name: string): size {
        reset();
        const big = Qt.size(1280, 800);
        switch (name) {
        case "MailWindow":
            return big;
        case "MailRail":
            MailLink.state = state({
                prefs: {
                    sidebar: "rail"
                }
            });
            return big;
        case "MailNarrow":
            view.item.reading = true;
            return Qt.size(760, 600);
        case "MailReply":
            view.item.reader.reply("all");
            return big;
        case "MailSharing":
            MailLink.state = state({
                sharing: true
            });
            return big;
        case "MailEmpty":
            MailLink.state = state({
                accounts: [],
                unread: 0
            });
            Mail.views = Fake.views.map(v => Object.assign({}, v, {
                    unread: 0
                }));
            Mail.mailboxes = [];
            Mail.rows = [];
            Mail.current = null;
            Mail.messages = [];
            return Qt.size(1100, 700);
        case "MailAdd":
            Mail.page = "add";
            return big;
        case "MailSettings":
            Mail.page = "settings";
            return big;
        case "MailFrom":
            shown = "from";
            return Qt.size(560, 300);
        case "HtmlAdapted":
        case "HtmlOriginal":
            Mail.current = Object.assign({}, Fake.rows[3], {
                subject: "This week: three premieres"
            });
            Mail.messages = Fake.letter(name === "HtmlOriginal");
            return Qt.size(1280, 800);
        }
        return big;
    }

    function next(): void {
        index += 1;
        if (index >= pages.length) {
            Qt.quit();
            return;
        }
        win.size = setUp(pages[index]);
        if (pages[index] === "MailAdd")
            Qt.callLater(() => {
                const add = view.item.addPage;
                if (add) {
                    add.typed = "sam.example@proton.me";
                    add.found = Fake.found;
                }
            });
        grab.restart();
    }

    Component.onCompleted: {
        MailLink.live = false;
        ThemeFile.fake = {
            style: root.style,
            font: "rubik"
        };
        Qt.callLater(root.next);
    }

    FloatingWindow {
        implicitWidth: 1300
        implicitHeight: 860
        color: Theme.surface

        Rectangle {
            id: win
            property size size: Qt.size(1280, 800)
            width: size.width
            height: size.height
            color: Look.surfaceColor("normal")
            Loader {
                id: view
                active: root.shown === "view"
                anchors.fill: parent
                sourceComponent: MailView {}
            }
            FromPicker {
                visible: root.shown === "from"
                x: 24
                y: 24
                width: parent.width - 48
                identity: Mail.identities()[2] ?? null
                open: true
            }
        }
        Timer {
            id: grab
            interval: 900
            onTriggered: {
                const path = root.out + "/" + root.pages[root.index] + "-" + root.style + ".png";
                win.grabToImage(r => {
                    r.saveToFile(path);
                    console.log("GALLERY WROTE " + path);
                    root.next();
                });
            }
        }
    }
}
