pragma Singleton

import Quickshell
import QtQuick
import Spectra.Mail.Html
import "../../core"

// What the Mail window shows and does, over MailLink: the sidebar's tree,
// the list of a view (or a search), the open conversation, compose and
// add account. Changes go to the service at once; it answers with
// `changed`, which refreshes what is shown. Data only.
Singleton {
    id: root

    readonly property var state: MailLink.state
    readonly property var accounts: state.accounts ?? []
    readonly property var prefs: state.prefs ?? ({})
    // A screen is shared: senders and subjects are hidden.
    readonly property bool sharing: state.sharing ?? false
    property var views: []
    property var mailboxes: []
    property string view: "unified:inbox"
    property string query: ""
    // A quick filter (QF1) over the view or the search: one of `filters`.
    property string filter: ""
    readonly property var filters: [
        {
            id: "",
            name: "All",
            icon: "",
            query: ""
        },
        {
            id: "unread",
            name: "Unread",
            icon: "mark_email_unread",
            query: "is:unread"
        },
        {
            id: "starred",
            name: "Starred",
            icon: "star",
            query: "is:starred"
        },
        {
            id: "files",
            name: "Files",
            icon: "attach_file",
            query: "has:file"
        },
        {
            id: "people",
            name: "People",
            icon: "person",
            query: "is:person"
        }
    ]
    property var rows: []
    property int total: 0
    property bool loading: false
    // The open conversation: its row and messages.
    property var current: null
    property var messages: []
    // Messages whose remote content was loaded this time only (by id; not
    // remembered, M14).
    property var remoteOnce: ({})
    property string error: ""
    // Accounts whose sidebar fold is closed.
    property var folded: ({})
    // The compose window (MC2): open, and what it starts with.
    property bool composing: false
    // A second link while a compose window is up: it comes forward.
    signal composeRaise
    property var draft: null
    property bool resumeOnLoad: false
    // The view lists mail going out (Sent, Drafts).
    readonly property bool outgoingView: ["unified:sent", "unified:drafts"].indexOf(view) >= 0 || mailboxes.some(b => b.id === view && (b.role === "sent" || b.role === "drafts"))
    // A saved reply draft to continue inline under its conversation.
    property var replyDraft: null
    // Add account / settings overlays.
    property string page: ""
    // {account, thread, id} to open when the next list comes (a notification).
    property var pendingOpen: null
    property bool fresh: false
    // tools/budget-probe: when each step to the first rows happened (times
    // and a count, nothing of a mail).
    readonly property bool probe: Quickshell.env("SPECTRA_MAIL_PROBE") === "1"
    property bool probed: false

    // tools/budget-probe's steps (StepProbe): what a step built.
    signal probeCounted(string what)
    function probeCount(what: string): void {
        if (probe)
            probeCounted(what);
    }

    function probeAt(stage: string): void {
        if (probe)
            console.log("MAIL PROBE at " + stage + " " + Date.now());
    }

    function account(name: string): var {
        return accounts.find(a => a.name === name) ?? null;
    }

    function identities(): var {
        const out = [];
        for (const a of accounts)
            for (const i of a.identities ?? [])
                out.push({
                    account: a.name,
                    address: i,
                    colour: a.colour
                });
        return out;
    }

    function viewName(id: string): string {
        const v = views.find(x => x.id === id);
        if (v)
            return v.name;
        const m = mailboxes.find(x => x.id === id);
        return m ? m.name : id;
    }

    function refreshTree(): void {
        MailLink.request({
            type: "tree"
        }, m => {
            if (m.type !== "tree")
                return;
            root.views = m.views;
            root.mailboxes = m.mailboxes;
        });
    }

    function setFilter(id: string): void {
        filter = id;
        refreshList();
    }

    // The search and the quick filter.
    function listQuery(): string {
        const f = filters.find(x => x.id === filter)?.query ?? "";
        return [query, f].filter(s => s !== "").join(" ");
    }

    function refreshList(): void {
        // Not under a drag: a new list would drop the dragged row's handler.
        if (MailMove.dragging) {
            MailMove.stale = true;
            return;
        }
        loading = true;
        const q = listQuery();
        const asked = view + "\n" + q;
        MailLink.request({
            type: "list",
            view: view,
            query: q,
            limit: 200
        }, m => {
            if (!root.probed)
                root.probeAt("answer");
            if (asked !== root.view + "\n" + root.listQuery())
                return;
            root.loading = false;
            if (m.type === "list") {
                if (!root.same(root.rows, m.rows))
                    root.rows = m.rows;
                if (root.probe && !root.probed && m.rows.length > 0) {
                    root.probed = true;
                    root.probeAt("listed");
                    Qt.callLater(() => console.log("MAIL PROBE listed " + m.rows.length));
                }
                root.total = m.total;
                root.error = "";
                const p = root.pendingOpen;
                if (p) {
                    root.pendingOpen = null;
                    root.open(m.rows.find(r => r.account === p.account && r.thread === p.thread) ?? {
                        id: p.id,
                        account: p.account,
                        thread: p.thread,
                        unread: true
                    }, false);
                }
            } else {
                root.error = m.error ?? "";
            }
        });
    }

    // Every way to mail (a view, a row, a search, a notification) leaves
    // the accounts page, as in the other apps.
    function show(id: string): void {
        page = "";
        filter = "";
        view = id;
        query = "";
        current = null;
        messages = [];
        refreshList();
        setPref("view", id);
    }

    function search(q: string): void {
        page = "";
        query = q;
        refreshList();
    }

    // A row opened: its conversation loads and it is marked read. `later`
    // (j, k): at once after a rest, else once the keys rest again
    // (loadLater), so a held key moves the selection without loading, or
    // marking, each mail it passes.
    function open(row: var, later: bool): void {
        current = row;
        messages = [];
        loadLater.waiting = false;
        if (!row) {
            loadLater.stop();
            return;
        }
        page = "";
        if (later && loadLater.running)
            loadLater.waiting = true;
        else
            load();
        if (later)
            loadLater.restart();
    }

    function load(): void {
        const row = current;
        if (!row)
            return;
        resumeOnLoad = true;
        reloadThread();
        if (row.unread)
            mark([row.id], true, undefined);
    }

    Timer {
        id: loadLater
        property bool waiting: false
        interval: 120
        onTriggered: if (waiting) {
            waiting = false;
            root.load();
        }
    }

    // A new answer that equals what is shown keeps it: the list and the
    // conversation then rebuild nothing (each `changed` asks again, and a
    // mark read is one).
    function same(a: var, b: var): bool {
        return a.length === b.length && JSON.stringify(a) === JSON.stringify(b);
    }

    function reloadThread(): void {
        const row = current;
        if (!row)
            return;
        MailLink.request({
            type: "thread",
            account: row.account,
            thread: row.thread
        }, m => {
            if (m.type !== "thread" || !root.current || root.current.thread !== m.thread)
                return;
            if (!root.same(root.messages, m.messages))
                root.messages = m.messages;
            for (const x of m.messages)
                if (root.remoteOnce[x.id] && x.body)
                    root.body(x.id, undefined, null);
            // Opened in Drafts: its draft is continued where it was written.
            const drafts = root.view === "unified:drafts" || root.mailboxes.some(b => b.id === root.view && b.role === "drafts");
            const d = m.messages.filter(x => x.draft);
            if (root.resumeOnLoad && drafts && d.length > 0)
                MailDrafts.resume(d[d.length - 1]);
            root.resumeOnLoad = false;
        });
    }

    function body(id: string, original: bool, done: var): void {
        MailLink.request({
            type: "body",
            id: id,
            original: original,
            remote: remoteOnce[id] ? true : undefined
        }, m => {
            if (m.type === "body") {
                root.messages = root.messages.map(x => x.id === id ? Object.assign({}, x, {
                        body: m.body
                    }) : x);
            }
            done?.(m);
        });
    }

    function loadRemoteOnce(id: string): void {
        remoteOnce = Object.assign({}, remoteOnce, {
            [id]: true
        });
        body(id, undefined, null);
    }

    function threadIds(): var {
        return messages.length > 0 ? messages.map(m => m.id) : current ? [current.id] : [];
    }

    function mark(ids: var, read: var, flagged: var): void {
        const o = {
            type: "mark",
            ids: ids
        };
        if (read !== undefined)
            o.read = read;
        if (flagged !== undefined)
            o.flagged = flagged;
        MailLink.request(o, null);
        rows = rows.map(r => ids.indexOf(r.id) < 0 ? r : Object.assign({}, r, read !== undefined ? {
                unread: !read
            } : {}, flagged !== undefined ? {
                flagged: flagged
            } : {}));
    }

    // One conversation's actions, for its keys and its row's buttons
    // (M20): read from the list's row, so a toggle sees the last mark
    // (`current` keeps the row as it was opened).
    function live(row: var): var {
        return rows.find(r => r.id === row.id) ?? row;
    }
    function toggleRead(row: var): void {
        const r = live(row);
        mark([r.id], !!r.unread, undefined);
    }
    function toggleStar(row: var): void {
        const r = live(row);
        mark([r.id], undefined, !r.flagged);
    }
    // The open one as its keys always did; another leaves the list whole,
    // the open one and the selection stay.
    function moveRow(row: var, to: string): void {
        if (current && row.id === current.id) {
            moveTo(threadIds(), to);
            return;
        }
        MailLink.request({
            type: "move",
            ids: [row.id],
            to: to,
            whole: true
        }, m => {
            if (m.error)
                root.error = m.error;
            else
                MailMove.moved(1, to.charAt(0).toUpperCase() + to.slice(1));
        });
        rows = rows.filter(r => r.id !== row.id);
    }

    // Archive, trash, spam: the conversation leaves the list at once.
    function moveTo(ids: var, to: string): void {
        MailLink.request({
            type: "move",
            ids: ids,
            to: to
        }, m => {
            if (m.error)
                root.error = m.error;
            else
                MailMove.moved(1, to.charAt(0).toUpperCase() + to.slice(1));
        });
        const i = rows.findIndex(r => current && r.id === current.id);
        rows = rows.filter(r => ids.indexOf(r.id) < 0 && !(current && r.thread === current.thread && r.account === current.account));
        open(rows.length > 0 ? rows[Math.min(Math.max(i, 0), rows.length - 1)] : null, false);
    }

    function send(draft: var, done: var): void {
        MailLink.request({
            type: "send",
            draft: draft
        }, m => done?.(m.error ?? ""));
    }

    function compose(d: var): void {
        draft = d ?? null;
        composing = true;
    }

    function setPref(key: string, value: var): void {
        MailLink.request({
            type: "set_pref",
            key: key,
            value: value
        }, null);
    }

    function allowRemote(sender: string, allow: bool): void {
        MailLink.request({
            type: "allow_remote",
            sender: sender,
            allow: allow
        }, () => root.reloadThread());
    }

    function original(sender: string, on: bool): void {
        MailLink.request({
            type: "original",
            sender: sender,
            on: on
        }, () => root.reloadThread());
    }

    function adapt(sender: string, on: bool): void {
        MailLink.request({
            type: "adapt",
            sender: sender,
            on: on
        }, () => root.reloadThread());
    }

    // `O`: a designed mail between as designed and adapted to the theme, a
    // plain one between themed and as sent; remembered per sender.
    function toggleLook(m: var): void {
        const look = m?.body?.look ?? "";
        if (m?.body?.designed)
            adapt(m.from_addr, look !== "adapted");
        else
            original(m.from_addr, look !== "original");
    }

    function sync(account: var): void {
        MailLink.request({
            type: "sync",
            account: account ?? ""
        }, null);
    }

    function sendTheme(): void {
        MailLink.send({
            type: "theme",
            surface: "" + Theme.surface,
            text: "" + Theme.onSurface
        });
    }

    Connections {
        target: MailLink
        function onReady() {
            root.probeAt("hello");
            root.sendTheme();
            root.fresh = true;
        }
        // The first state after hello: the view the window was left on.
        function onStateChanged() {
            if (!root.fresh)
                return;
            root.fresh = false;
            root.probeAt("state");
            const v = root.prefs.view;
            if (v)
                root.view = v;
            root.refreshTree();
            root.refreshList();
        }
        function onMessage(msg) {
            if (msg.type === "changed") {
                root.refreshTree();
                root.refreshList();
                if (root.current && msg.accounts.indexOf(root.current.account) >= 0)
                    root.reloadThread();
            } else if (msg.type === "show") {
                // The launcher's activation token goes first: the window this
                // opens (or the one it raises) takes the focus with it.
                Activation.offer(msg.activation ?? "");
                if (msg.view)
                    root.show(msg.view);
                // A notification's mail: opened once the list is there.
                if (msg.open) {
                    root.pendingOpen = msg.open;
                    root.refreshList();
                }
                // compose --to/--group, a mailto: URL: the fields to start with.
                if (msg.compose) {
                    const d = {
                        to: msg.to ?? [],
                        cc: msg.cc ?? [],
                        bcc: msg.bcc ?? [],
                        group: msg.group ?? "",
                        subject: msg.subject ?? "",
                        text: msg.text ?? ""
                    };
                    const filled = d.to.length + d.cc.length + d.bcc.length > 0 || d.group !== "" || d.subject !== "" || d.text !== "";
                    const up = root.composing;
                    root.compose(filled ? d : null);
                    if (up)
                        root.composeRaise();
                }
            }
        }
    }

    Connections {
        target: Theme
        function onSurfaceChanged() {
            root.sendTheme();
            root.reloadThread();
        }
    }
}
