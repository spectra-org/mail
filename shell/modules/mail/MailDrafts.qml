pragma Singleton

import Quickshell
import QtQuick

// Drafts and sending, for the compose window and the inline reply: saves
// (the service keeps them here at once and on the server's Drafts),
// discards with an undo, reopens a saved draft, completes addresses.
// Data only.
Singleton {
    id: root

    // Saved after this long without typing.
    readonly property int quiet: 1500

    // `done(draft_id, error)`.
    function save(d: var, done: var): void {
        MailLink.request({
            type: "save_draft",
            draft: d
        }, m => done?.(m.draft_id ?? "", m.type === "draft_saved" ? "" : (m.error ?? "")));
    }

    // Gone at once; Undo (z) saves `d` again before the server sees it.
    function discard(d: var): void {
        if (!d || !d.draft_id)
            return;
        MailLink.request({
            type: "discard_draft",
            account: d.account,
            draft_id: d.draft_id
        }, () => {
            Mail.refreshList();
            Mail.reloadThread();
        });
        MailMove.offer("Draft discarded", () => root.save(d, () => {
                Mail.refreshList();
                Mail.reloadThread();
                MailMove.say("Draft back in Drafts");
            }));
    }

    // `done(draft)` (null on an error).
    function open(id: string, done: var): void {
        MailLink.request({
            type: "open_draft",
            id: id
        }, m => {
            if (m.type === "draft_of")
                done(m.draft);
            else {
                Mail.error = m.error ?? "";
                done(null);
            }
        });
    }

    // `done(["Name <addr>", …])`.
    function contacts(prefix: string, done: var): void {
        MailLink.request({
            type: "contacts",
            prefix: prefix
        }, m => done(m.contacts ?? []));
    }

    // Continues a saved draft where it was written: a reply under its
    // conversation (the reader opens it inline), a new mail in the
    // compose window.
    function resume(message: var): void {
        open(message.id, d => {
            if (!d)
                return;
            if (d.reply_to)
                Mail.replyDraft = d;
            else
                Mail.compose(d);
        });
    }
}
