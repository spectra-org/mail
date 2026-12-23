pragma Singleton

import Quickshell
import QtQuick

// Proton's categories (M24 CT2a): the tabs over a Proton inbox and the
// unified inbox (when an account's Bridge serves them), the open tab as a
// `category:` term of the list, unread per tab, and a conversation moved
// to another category (a tab's drop, the reader's chip), with Undo.
Singleton {
    id: root

    readonly property var all: ["primary", "social", "promotions", "newsletters", "transactions", "updates"]
    // `[proton.categories]`.
    readonly property var config: MailLink.state.categories ?? ({})
    // Primary first, then the shown ones in Proton's order.
    readonly property var tabs: all.filter(c => c === "primary" || (config.show ?? ["social", "promotions", "newsletters"]).indexOf(c) >= 0)
    readonly property bool counts: config.counts ?? false
    readonly property bool active: (config.enable ?? true) && on(Mail.view)
    property string tab: "primary"
    property var unread: ({})
    // The reader chip's menu is open.
    property bool menu: false

    // A Proton inbox whose Bridge serves categories, or the unified inbox
    // with one such account.
    function on(view: string): bool {
        const has = a => Mail.mailboxes.some(b => b.kind === "category" && (a === "" || b.account === a));
        if (view === "unified:inbox")
            return has("");
        const m = Mail.mailboxes.find(b => b.id === view);
        return !!m && m.role === "inbox" && has(m.account);
    }

    // The account has categories (the reader's chip, a drop's target).
    function of(account: string): bool {
        return (config.enable ?? true) && Mail.mailboxes.some(b => b.kind === "category" && b.account === account);
    }

    function name(c: string): string {
        return c === "" ? "" : c.charAt(0).toUpperCase() + c.slice(1);
    }

    function icon(c: string): string {
        return ({
                primary: "inbox",
                social: "group",
                promotions: "sell",
                newsletters: "newspaper",
                transactions: "receipt_long",
                updates: "info"
            })[c] ?? "label";
    }

    // The list's term for the open tab.
    function term(): string {
        return active ? "category:" + tab : "";
    }

    function pick(c: string): void {
        if (c === tab)
            return;
        tab = c;
        Mail.current = null;
        Mail.messages = [];
        Mail.refreshList();
    }

    function refresh(): void {
        if (!active || !MailLink.live) {
            unread = {};
            return;
        }
        const v = Mail.view;
        MailLink.request({
            type: "tabs",
            view: v
        }, m => {
            if (m.type === "tabs" && v === Mail.view)
                root.unread = m.unread;
        });
    }

    // Rows (each its conversation) to `c`: they leave the open tab at once.
    function move(ids: var, c: string): void {
        if (ids.length === 0 || c === "")
            return;
        MailLink.request({
            type: "categorize",
            ids: ids,
            category: c
        }, m => {
            if (m.error) {
                Mail.error = m.error;
                return;
            }
            MailMove.moved(ids.length, root.name(c));
            Mail.refreshList();
            root.refresh();
        });
        if (active && c !== tab) {
            const gone = Mail.rows.filter(r => ids.indexOf(r.id) >= 0);
            Mail.rows = Mail.rows.filter(r => ids.indexOf(r.id) < 0);
            if (Mail.current && gone.some(r => r.thread === Mail.current.thread && r.account === Mail.current.account))
                Mail.open(null, false);
        }
    }

    Connections {
        target: Mail
        function onViewChanged() {
            root.tab = "primary";
            root.refresh();
        }
        function onMailboxesChanged() {
            root.refresh();
        }
    }
    Connections {
        target: MailLink
        function onMessage(msg) {
            if (msg.type === "changed")
                root.refresh();
        }
    }
}
