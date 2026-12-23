pragma Singleton

import Quickshell
import QtQuick
import "../../core"

// Managing folders and labels (M24 LM1, FM1a): what an account allows,
// the sidebar's open menu, the box being renamed, made or deleted, and
// the requests. Data only; the menu and the fields are the design's.
Singleton {
    id: root

    // The open menu: the box (a mailbox, or an account's row: `{account}`)
    // and the item it hangs from.
    property var menuBox: null
    property Item menuAt: null
    // Renamed in place: a mailbox id.
    property string renaming: ""
    // A new box being named: {account, kind, parent} ("" parent: the top).
    property var making: null
    // A delete waiting for its confirm: a mailbox id.
    property string deleting: ""

    function caps(account: string): var {
        return Mail.account(account)?.manage ?? {
            folders: false,
            nest: false,
            labels: false
        };
    }

    // System boxes and Proton's categories are not yours to change.
    function editable(b: var): bool {
        return !!b && b.role === "custom" && (b.kind === "folder" || b.kind === "tag");
    }

    function openMenu(b: var, at: Item): void {
        menuBox = b;
        menuAt = at;
    }

    function closeMenu(): void {
        menuBox = null;
        menuAt = null;
    }

    function startMaking(account: string, kind: string, parent: string): void {
        closeMenu();
        renaming = "";
        deleting = "";
        making = {
            account: account,
            kind: kind,
            parent: parent
        };
    }

    function startRenaming(id: string): void {
        closeMenu();
        making = null;
        deleting = "";
        renaming = id;
    }

    function startDeleting(id: string): void {
        closeMenu();
        making = null;
        renaming = "";
        deleting = id;
    }

    function cancel(): void {
        making = null;
        renaming = "";
        deleting = "";
    }

    function reply(m: var): void {
        if (m.error)
            Mail.error = m.error;
        Mail.refreshTree();
    }

    // A folder or label; a new label goes on `labelIds` (conversations).
    function create(account: string, kind: string, parent: string, name: string, labelIds: var): void {
        making = null;
        if (name.trim() === "")
            return;
        MailLink.request({
            type: "create_box",
            account: account,
            kind: kind,
            parent: parent,
            name: name,
            label_ids: labelIds ?? []
        }, m => root.reply(m));
    }

    function rename(id: string, name: string): void {
        renaming = "";
        const b = Mail.mailboxes.find(x => x.id === id);
        if (!b || name.trim() === "" || name.trim() === leaf(b))
            return;
        MailLink.request({
            type: "rename_box",
            id: id,
            name: name
        }, m => root.reply(m));
    }

    // Deleted after the confirm; `z` takes it back while the service holds it.
    function remove(id: string): void {
        deleting = "";
        const b = Mail.mailboxes.find(x => x.id === id);
        if (Mail.view === id || Mail.view.startsWith(id + "/"))
            Mail.show("unified:inbox");
        MailLink.request({
            type: "delete_box",
            id: id
        }, m => {
            root.reply(m);
            if (!m.error && b)
                MailMove.held("Deleted " + (b.kind === "tag" ? "label " : "folder ") + leaf(b));
        });
    }

    // A box's own name (Proton names a subfolder by its path: Trips/2026).
    function leaf(b: var): string {
        return (b?.name ?? "").split("/").pop();
    }
}
