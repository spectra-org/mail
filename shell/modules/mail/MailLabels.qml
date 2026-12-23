pragma Singleton

import Quickshell
import QtQuick
import "../../core"

// Labels (M16, LB1a): an account's labels (its tag mailboxes), a label's
// name, on or off for a conversation, the picker's open state (`l`). Data
// only; the chips and the picker are the design's.
Singleton {
    id: root

    // The label picker over the conversation.
    property bool picking: false

    // The account's labels: its tag mailboxes (`id`, `name`).
    function of(account: string): var {
        return Mail.mailboxes.filter(b => b.account === account && b.kind === "tag");
    }

    // A label id's name (`Personal/Labels/Family` → Family).
    function name(id: string): string {
        return Mail.mailboxes.find(b => b.id === id)?.name ?? id.split("/").pop();
    }

    // The open conversation's labels: every message's, once each.
    function current(): var {
        const out = [];
        for (const m of Mail.messages)
            for (const l of m.labels ?? [])
                if (out.indexOf(l) < 0)
                    out.push(l);
        return out.length > 0 || Mail.messages.length > 0 ? out : (Mail.current?.labels ?? []);
    }

    // The account labels mail (Proton): the picker opens even with none yet.
    function can(account: string): bool {
        return MailBoxes.caps(account).labels || of(account).length > 0;
    }

    // A new label of the account, put on the open conversation (M24 LM1).
    function create(account: string, name: string): void {
        MailBoxes.create(account, "tag", "", name, Mail.threadIds());
    }

    // On or off for the open conversation (the service changes it at once
    // and tells the lists).
    function set(label: string, on: bool): void {
        const ids = Mail.threadIds();
        if (ids.length === 0)
            return;
        MailLink.request({
            type: "label",
            ids: ids,
            label: label,
            on: on
        }, m => {
            if (m.error)
                Mail.error = m.error;
        });
    }
}
