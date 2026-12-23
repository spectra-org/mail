import Quickshell
import Quickshell.Io
import QtQuick
import QtTest
import "shell/core"
import "shell/modules/mail"
import "shell/designs/minimal"
import "shell/designs/minimal/mail/window"
import "shell/designs/minimal/mail/spell"
import "shell/designs/minimal/blocks"
import "fake.js" as Fake
import "people.js" as People

// The Mail window off-screen with fake data (render.sh): one picture per
// state of the mockups (MW1 with its rail, MR1, MC1/MC2, add account,
// M9's HTML looks), each written as a PNG.
ShellRoot {
    id: root

    readonly property string out: Quickshell.env("GALLERY_OUT") || "."
    readonly property string style: Quickshell.env("GALLERY_STYLE") || "filled"
    readonly property var all: ["MailWindow", "MailRail", "MailOne", "MailOneRail", "MailOneFolders", "MailKeys", "MailNarrow", "MailNarrowList", "MailReply", "MailSharing", "MailEmpty", "MailAccounts", "MailAccountWork", "MailAccountAdd", "MailAccountServers", "MailFrom", "HtmlAdapted", "HtmlOriginal", "HtmlBooking", "HtmlNews", "HtmlDark", "HtmlNarrow", "HtmlDigest", "HtmlDigestAdapted", "HtmlDigestNarrow", "HtmlNewsAdapted", "HtmlBookingAdapted", "HtmlNotification", "HtmlNotificationAdapted", "HtmlNotificationNarrow", "ComposeGroup", "ComposeContacts", "ComposeChips", "ComposeChipsTyping", "ComposeChipsSelected", "ComposeChipsTip", "ComposeChipsTipStranger", "ComposeChipsWrap", "ComposeChipsFolded", "ComposeChipsSharing", "ComposeSpell", "MailLabels", "MailCategories", "MailCategoryDrag", "MailCategoryMenu", "MailLabelCreate", "MailBoxMenu", "MailBoxRename", "MailBoxNew", "MailBoxDelete", "MailRowActions", "MailRowActionsStarred", "MailRowActionsKeys", "MailContacts", "MailContactStranger", "MailContactExisting", "MailContactAdded", "MailContactNone", "MailContactsSharing", "MailWindowControls", "MailWindowControlsNarrow", "MailWindowControlsMax", "ComposeWindowControls"]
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
            keys: ({}),
            spell: ({
                    languages: ["en_US", "de_DE"],
                    installed: ["de_DE", "en_US"]
                })
        }, extra ?? {});
    }

    function reset(): void {
        MailLink.live = false;
        host.ownControls = false;
        host.frameless = false;
        host.maximized = false;
        Mail.composing = false;
        if (view.item)
            view.item.sheetOpen = false;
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
        MailCategories.tab = "primary";
        MailCategories.unread = {};
        MailCategories.menu = false;
        MailPeople.open = false;
        MailPeople.added = null;
        MailPeople.error = "";
        MailLabels.picking = false;
        MailBoxes.cancel();
        MailBoxes.closeMenu();
        MailMove.clear();
        MailMove.dragging = false;
        MailMove.over = "";
        Mail.current = Fake.rows[1];
        Mail.messages = Fake.thread;
        shown = "view";
    }

    // M19's pages (people.js): photos from photos/.
    function people(name: string): size {
        const d = People.data(Fake.rows, n => Qt.resolvedUrl("photos/" + n + ".svg").toString().replace("file://", ""));
        const none = name === "MailContactNone";
        MailLink.state = state({
            contacts: !none,
            sharing: name === "MailContactsSharing"
        });
        Mail.rows = none ? Fake.rows : d.rows;
        const stranger = name !== "MailContacts" && name !== "MailContactsSharing";
        Mail.current = stranger ? Object.assign({}, Mail.rows[1], {
            subject: d.stranger[0].subject
        }) : Mail.rows[0];
        Mail.messages = stranger ? d.stranger : d.thread;
        if (name === "MailContactsSharing")
            return Qt.size(1280, 800);
        if (name === "MailContactAdded") {
            MailPeople.added = {
                text: "Added Elena Rossi to Contacts",
                id: "me/contacts/elena.vcf",
                address: d.elena.address,
                created: true
            };
            return Qt.size(1280, 800);
        }
        // The card hangs below the message header, left-aligned with its avatar in the conversation.
        MailPeople.at = Qt.rect(682, 172, 110, 36);
        MailPeople.address = stranger ? d.elena.address : d.maya.address;
        MailPeople.headerName = stranger ? "Elena Rossi" : "M. Lindqvist";
        MailPeople.person = stranger ? d.elena : d.maya;
        MailPeople.mode = name === "MailContactExisting" ? "existing" : "card";
        MailPeople.open = true;
        if (name === "MailContactExisting")
            existing.start();
        return Qt.size(1280, 800);
    }
    // After the search field's own (empty) answer.
    Timer {
        id: existing
        interval: 400
        onTriggered: MailPeople.found = People.data(Fake.rows, n => "").existing
    }

    function setUp(name: string): size {
        reset();
        const big = Qt.size(1280, 800);
        // Sync news in the sidebar foot (MB1a): Home offline.
        const homeOff = Fake.accounts.map(a => a.name === "Home" ? Object.assign({}, a, {
                status: "offline",
                error: "connection"
            }) : a);
        // The window without the desktop's title bar (179 WC1): its own
        // buttons at the header's end; maximized: the restore icon.
        if (name.startsWith("MailWindowControls") || name === "ComposeWindowControls") {
            const size = name === "MailWindowControlsNarrow" ? setUp("MailNarrowList") : name === "ComposeWindowControls" ? Qt.size(720, 640) : setUp("MailOne");
            host.ownControls = true;
            host.frameless = true;
            host.maximized = name === "MailWindowControlsMax";
            if (name === "ComposeWindowControls") {
                shown = "composewin";
                Mail.draft = ({
                        to: ["sam@northwind.example"],
                        subject: "Dinner on Friday",
                        text: "Hi Sam,\n\nthe table is booked for seven."
                    });
                Mail.composing = true;
            }
            return size;
        }
        switch (name) {
        case "MailWindow":
            MailLink.state = state({
                accounts: homeOff
            });
            return big;
        case "MailRail":
            MailLink.state = state({
                accounts: homeOff,
                prefs: {
                    sidebar: "rail"
                }
            });
            return big;
        // One account only (the user's case): its mailboxes and mail. A mail
        // waits to go out (MB1a's news), but not under the Folders flyout.
        case "MailOne":
        case "MailOneRail":
        case "MailOneFolders":
        case "MailBoxMenu":
        case "MailBoxRename":
        case "MailBoxNew":
        case "MailBoxDelete":
            MailLink.state = state({
                accounts: Fake.accounts.filter(a => a.name === "Personal").map(a => Object.assign({}, a, {
                        pending: name === "MailOneFolders" ? 0 : 1
                    })),
                unread: 2,
                prefs: {
                    sidebar: name === "MailOne" || name.startsWith("MailBox") ? "open" : "rail"
                }
            });
            Mail.mailboxes = Fake.mailboxes.filter(b => b.account === "Personal");
            Mail.rows = Fake.rows.filter(r => r.account === "Personal");
            Mail.total = Mail.rows.length;
            if (name === "MailBoxRename")
                MailBoxes.renaming = "Personal/Labels/Family";
            if (name === "MailBoxNew")
                MailBoxes.making = {
                    account: "Personal",
                    kind: "folder",
                    parent: "Personal/Folders/Receipts"
                };
            if (name === "MailBoxDelete")
                MailBoxes.deleting = "Personal/Folders/Travel plans";
            Mail.current = Mail.rows[0] ?? null;
            return big;
        // A row's quick actions (M20) with two rows selected: the pointer
        // on an unread row, on a selected starred one; after `j`.
        case "MailRowActions":
        case "MailRowActionsStarred":
            MailMove.selected = [Fake.rows[5].id, Fake.rows[6].id];
            return big;
        case "MailRowActionsKeys":
            Mail.current = Fake.rows[0];
            return big;
        // The keys sheet (`?`, MB1a).
        case "MailKeys":
            view.item.sheetOpen = true;
            return big;
        // Inbox categories and labels (M16): CT1a tabs, LB1a chips, the picker open.
        case "MailLabelCreate":
        case "MailLabels":
            MailLink.state = state({
                accounts: Fake.accounts.filter(a => a.name === "Personal"),
                unread: 2
            });
            Mail.mailboxes = Fake.mailboxes.filter(b => b.account === "Personal");
            Mail.view = "Personal/INBOX";
            Mail.rows = Fake.rows.filter(r => r.account === "Personal");
            Mail.total = Mail.rows.length;
            Mail.current = Mail.rows[0];
            Mail.messages = Fake.labelled;
            MailLabels.picking = true;
            return big;
        // Proton's categories (M24 CT2a): the tabs (a dot on Social), the
        // chip; a drag of two rows over Promotions; the chip's menu.
        case "MailCategories":
        case "MailCategoryDrag":
        case "MailCategoryMenu":
            MailLink.state = state({
                accounts: Fake.accounts.filter(a => a.name === "Personal"),
                unread: 2
            });
            Mail.mailboxes = Fake.mailboxes.filter(b => b.account === "Personal").concat(Fake.categoryBoxes);
            Mail.view = "Personal/INBOX";
            Mail.rows = Fake.rows.filter(r => r.account === "Personal").map(r => Object.assign({}, r, {
                    category: "primary"
                }));
            Mail.total = Mail.rows.length;
            Mail.current = Mail.rows[0];
            Mail.messages = Fake.labelled;
            MailCategories.unread = {
                primary: 2,
                social: 1,
                promotions: 0,
                newsletters: 0
            };
            if (name === "MailCategoryDrag") {
                MailMove.selected = [Mail.rows[1].id, Mail.rows[2].id];
                MailMove.start(Mail.rows[1]);
                MailMove.over = "category:promotions";
                MailMove.overName = "Promotions";
                MailMove.pos = Qt.point(470, 150);
            }
            if (name === "MailCategoryMenu")
                MailCategories.menu = true;
            return big;
        // Senders as contacts (M19): CR1 rows, the CC1 card of a contact, of a
        // stranger (and Add to existing), CA1's toast, without Contacts, sharing.
        case "MailContacts":
        case "MailContactStranger":
        case "MailContactExisting":
        case "MailContactAdded":
        case "MailContactNone":
        case "MailContactsSharing":
            return root.people(name);
        case "MailNarrow":
            view.item.reading = true;
            return Qt.size(760, 600);
        // The list alone in a narrow window: the head over the whole pane.
        case "MailNarrowList":
            view.item.reading = false;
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
        case "MailAccounts":
        case "MailAccountWork":
        case "MailAccountAdd":
        case "MailAccountServers":
            // Home's password was refused: the page opens on it.
            MailLink.state = state({
                accounts: Fake.accounts.map(a => a.name === "Home" ? Object.assign({}, a, {
                        status: "sign_in",
                        login: "needed",
                        error: "the server refused the password"
                    }) : a)
            });
            Mail.page = "accounts";
            return big;
        // A group of Contacts in a new mail (CG3): one folded, one unfolded
        // with a member left out and one without an address; completion open.
        case "ComposeGroup":
            shown = "group";
            typeIn.restart();
            return Qt.size(640, 420);
        // Completion as Contacts look elsewhere (M19): a contact with its photo, one without, a stranger, a group.
        case "ComposeContacts":
            shown = "contacts";
            typeIn.restart();
            return Qt.size(640, 420);
        // The To field's chips (M22 RC1), one picture per state (ChipsPage).
        case "ComposeChips":
        case "ComposeChipsTyping":
        case "ComposeChipsSelected":
        case "ComposeChipsTip":
        case "ComposeChipsTipStranger":
        case "ComposeChipsWrap":
        case "ComposeChipsFolded":
        case "ComposeChipsSharing":
            MailLink.state = state({
                contacts: true,
                sharing: name === "ComposeChipsSharing"
            });
            MailPeople.who = People.chips(n => Qt.resolvedUrl("photos/" + n + ".svg").toString().replace("file://", "")).who;
            chips.active = false;
            shown = "chips";
            chips.page = name;
            chips.active = true;
            return Qt.size(720, name === "ComposeChipsWrap" || name === "ComposeChipsTyping" ? 460 : 300);
        // Spellcheck in compose (SP1a): two words marked, the quoted line and
        // the link not; the menu open on the first.
        case "ComposeSpell":
            shown = "spell";
            return Qt.size(640, 380);
        case "MailFrom":
            shown = "from";
            return Qt.size(560, 300);
        // The demo's HTML mail as the service paints it (M14), in HtmlView (M15).
        case "HtmlAdapted":
        case "HtmlOriginal":
        case "HtmlBooking":
        case "HtmlNews":
        case "HtmlDark":
        case "HtmlNarrow":
        case "HtmlDigest":
        case "HtmlDigestAdapted":
        case "HtmlDigestNarrow":
        case "HtmlNewsAdapted":
        case "HtmlBookingAdapted":
        case "HtmlNotification":
        case "HtmlNotificationAdapted":
        case "HtmlNotificationNarrow":
            {
                const l = ({
                        HtmlAdapted: ["receipt", "Orbit Books", "orders@orbitbooks.example.org", "Your order 20417 has shipped"],
                        HtmlOriginal: ["newsOriginal", "Harbour Cinema", "news@harbourcinema.example.org", "This week at the cinema"],
                        HtmlBooking: ["booking", "Gästehaus Lindenhof", "buchung@lindenhof.example.org", "Deine Buchung ist bestätigt"],
                        HtmlNews: ["news", "Harbour Cinema", "news@harbourcinema.example.org", "This week at the cinema"],
                        HtmlDark: ["dark", "Nightjar Radio", "hello@nightjar.example.org", "Tonight: the long night mix"],
                        HtmlNarrow: ["news", "Harbour Cinema", "news@harbourcinema.example.org", "This week at the cinema"],
                        HtmlDigest: ["digest", "Example Forum", "summary@forum.example.org", "[Example Forum] Summary"],
                        HtmlDigestAdapted: ["digestAdapted", "Example Forum", "summary@forum.example.org", "[Example Forum] Summary"],
                        HtmlDigestNarrow: ["digest", "Example Forum", "summary@forum.example.org", "[Example Forum] Summary"],
                        HtmlNewsAdapted: ["newsAdapted", "Harbour Cinema", "news@harbourcinema.example.org", "This week at the cinema"],
                        HtmlBookingAdapted: ["bookingAdapted", "Gästehaus Lindenhof", "buchung@lindenhof.example.org", "Deine Buchung ist bestätigt"],
                        HtmlNotification: ["notification", "Tracker", "notifications@tracker.example.org", "Re: [os/installer] Installer loses the disk (#4211)"],
                        HtmlNotificationAdapted: ["notificationAdapted", "Tracker", "notifications@tracker.example.org", "Re: [os/installer] Installer loses the disk (#4211)"],
                        HtmlNotificationNarrow: ["notification", "Tracker", "notifications@tracker.example.org", "Re: [os/installer] Installer loses the disk (#4211)"]
                    })[name];
                const bodies = JSON.parse(htmlFile.text() || "{}");
                if (!bodies[l[0]])
                    console.log("GALLERY FAIL " + name + ": no GALLERY_HTML");
                Mail.current = Object.assign({}, Fake.rows[3], {
                    subject: l[3]
                });
                Mail.messages = Fake.letter(bodies[l[0]] ?? null, l[1], l[2], l[3]);
                // The digest wide enough to show its column centred.
                return name.endsWith("Narrow") ? Qt.size(1000, 800) : name.startsWith("HtmlDigest") ? Qt.size(1680, 1000) : Qt.size(1280, 900);
            }
        }
        return big;
    }

    // The item named `name` under `item` (the add form inside the page's loader).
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

    function next(): void {
        index += 1;
        if (index >= pages.length) {
            Qt.quit();
            return;
        }
        ev.mouseMove(win, 1, 1, -1, Qt.NoButton, Qt.NoModifier);
        win.size = setUp(pages[index]);
        const p = pages[index];
        if (p.startsWith("MailRowActions"))
            Qt.callLater(() => {
                const list = root.find(view.item, "mailList");
                if (p === "MailRowActionsKeys") {
                    view.item.key({
                        text: "j",
                        key: Qt.Key_J,
                        accepted: false
                    });
                    return;
                }
                const row = list.itemAtIndex(p === "MailRowActions" ? 0 : 5);
                ev.mouseMove(row, row.width - 60, row.height - 30, -1, Qt.NoButton, Qt.NoModifier);
            });
        if (p === "MailAccountWork" || p === "MailAccountAdd" || p === "MailAccountServers")
            Qt.callLater(() => {
                const page = view.item.accountsPage;
                page.pick(p === "MailAccountWork" ? "Work" : "+");
                if (p === "MailAccountWork")
                    return;
                Qt.callLater(() => {
                    const add = root.find(page, "mailAccountAdd");
                    if (!add)
                        return;
                    add.type(p === "MailAccountAdd" ? "sam.example@proton.me" : "sam@northwind.example");
                    add.use(p === "MailAccountAdd" ? Fake.found : Fake.foundImap);
                    if (p === "MailAccountServers")
                        add.step = 2;
                });
            });
        // FM1a's menu on a folder, as by its button.
        if (p === "MailBoxMenu")
            Qt.callLater(() => {
                const it = root.find(view.item, "box:Personal/Folders/Receipts");
                if (it)
                    MailBoxes.openMenu(Mail.mailboxes.find(b => b.id === "Personal/Folders/Receipts"), it);
            });
        // A name typed that is no label yet: Create label.
        if (p === "MailLabelCreate")
            Qt.callLater(() => {
                const f = root.find(view.item, "labelFilter");
                if (f)
                    f.text = "Receipts";
            });
        // The rail's Folders flyout, opened as by a press.
        if (p === "MailOneFolders")
            Qt.callLater(() => root.find(view.item, "railFolders")?.clicked());
        grab.restart();
    }

    TestEvent {
        id: ev
    }

    FileView {
        id: htmlFile
        path: Quickshell.env("GALLERY_HTML") || ""
        blockLoading: true
    }

    Component.onCompleted: {
        MailLink.live = false;
        ThemeFile.fake = {
            style: root.style,
            font: "rubik"
        };
        Qt.callLater(root.next);
    }

    // The real compose window (its header, the controls), a window of its own.
    LazyLoader {
        id: composeWin
        active: Mail.composing && root.shown === "composewin"
        ComposeWindow {}
    }

    FloatingWindow {
        id: host
        property bool ownControls: false
        property bool frameless: false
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
            Column {
                visible: root.shown === "group" || root.shown === "contacts"
                x: 24
                y: 24
                width: parent.width - 48
                spacing: Look.space.sm
                AddressField {
                    width: parent.width
                    placeholder: "To"
                    text: root.shown === "contacts" ? "Ana Weiss <ana@example.org>, " : "Sam <sam@northwind.example>, "
                    groups: root.shown === "group" ? Fake.groups : []
                }
                AddressField {
                    id: typing
                    width: parent.width
                    icon: "group"
                    placeholder: "Cc"
                    // Typed in the focused field (unfocused it would be a chip); the
                    // popup after the field's own lookup.
                    TestEvent {
                        id: typeEv
                    }
                    Timer {
                        id: typeIn
                        interval: 200
                        onTriggered: {
                            typing.forceActiveFocus();
                            typing.text = "";
                            for (const ch of root.shown === "contacts" ? "ma" : "fam")
                                typeEv.keyClick(Qt.Key_A + ch.charCodeAt(0) - 97, Qt.NoModifier, -1);
                            fill.start();
                        }
                    }
                    Timer {
                        id: fill
                        interval: 400
                        onTriggered: typing.found = root.shown === "contacts" ? Fake.contactCompletions(n => Qt.resolvedUrl("photos/" + n + ".svg").toString().replace("file://", "")) : Fake.completions
                    }
                }
            }
            Loader {
                id: chips
                property string page: ""
                active: false
                visible: root.shown === "chips"
                anchors.fill: parent
                sourceComponent: ChipsPage {
                    name: chips.page
                }
            }
            Loader {
                active: root.shown === "spell"
                x: 24
                y: 24
                width: parent.width - 48
                height: parent.height - 48
                sourceComponent: Column {
                    spacing: Look.space.sm
                    Rectangle {
                        width: parent.width
                        height: parent.height - lang.height - Look.space.sm
                        radius: Look.radiusSmall
                        color: Theme.surfaceContainerHigh
                        TextEdit {
                            id: spellBody
                            x: Look.space.md
                            y: Look.space.md
                            width: parent.width - 2 * Look.space.md
                            height: parent.height - 2 * Look.space.md
                            wrapMode: TextEdit.Wrap
                            font.family: Look.fontFamily
                            font.pixelSize: Look.type.body.size
                            color: Theme.onSurface
                            text: Fake.spellText
                            SpellCheck {
                                id: spellCheck
                                language: MailSpell.language
                                check: (l, t, done) => done(Fake.spellRanges(t))
                                suggest: (l, w, done) => done(Fake.spellWrong[w] ?? [])
                                Timer {
                                    running: true
                                    interval: 300
                                    onTriggered: spellCheck.openAt(spellCheck.ranges[0]?.[0] ?? -1)
                                }
                            }
                        }
                    }
                    SpellLanguage {
                        id: lang
                        languages: MailSpell.languages
                        installed: MailSpell.installed
                    }
                }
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
                (root.shown === "composewin" ? composeWin.item.contentItem.children[0] : win).grabToImage(r => {
                    r.saveToFile(path);
                    console.log("GALLERY WROTE " + path);
                    root.next();
                });
            }
        }
    }
}
