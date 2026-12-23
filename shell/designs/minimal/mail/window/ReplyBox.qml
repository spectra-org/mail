import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."
import "../spell"

// The inline reply (MC1): under the conversation, for replies and
// forwards (a new mail gets the compose window). From the identity the
// mail came to; saved as a draft while you type, so it shows in the
// conversation and in Drafts and comes back here. Ctrl+Enter sends; Esc
// closes it and keeps the draft; Discard drops it (Undo, z).
//   mode: "reply" | "all" | "forward"; message (the one answered);
//   saved (a draft to continue, or null); closed()
Rectangle {
    id: root

    property string mode: "reply"
    property var message: ({})
    property var saved: null
    property string draftId: saved?.draft_id ?? ""
    property string error: ""
    property bool sending: false
    property bool dirty: false
    readonly property var account: Mail.account(message.account ?? "")
    readonly property var mine: account?.identities ?? []
    readonly property string from: {
        if (saved?.from)
            return saved.from;
        const to = (message.to ?? []).concat(message.cc ?? []).join(" ").toLowerCase();
        return mine.find(i => to.indexOf(i.toLowerCase()) >= 0) ?? account?.address ?? "";
    }
    readonly property var recipients: {
        if (saved)
            return saved.to ?? [];
        if (mode === "forward")
            return [];
        const named = (n, a) => n ? n + " <" + a + ">" : a;
        const out = [named(message.from_name, message.from_addr ?? "")];
        const seen = [(message.from_addr ?? "").toLowerCase()];
        if (mode === "all")
            for (const a of (message.to ?? []).concat(message.cc ?? [])) {
                const addr = a.indexOf("<") >= 0 ? a.slice(a.indexOf("<") + 1, a.indexOf(">")) : a;
                if (mine.every(i => i.toLowerCase() !== addr.toLowerCase()) && seen.indexOf(addr.toLowerCase()) < 0) {
                    out.push(a);
                    seen.push(addr.toLowerCase());
                }
            }
        return out;
    }
    signal closed

    function draft(): var {
        return {
            account: message.account,
            from: from,
            to: to.addresses,
            subject: saved?.subject ?? "",
            text: editor.text,
            reply_to: mode === "forward" ? "" : message.id,
            forward_of: mode === "forward" ? message.id : "",
            draft_id: draftId,
            attachments: files.files
        };
    }

    function touched(): void {
        dirty = true;
        error = "";
        autosave.restart();
    }

    function saveNow(done: var): void {
        autosave.stop();
        if (!dirty || (editor.text.trim() === "" && files.files.length === 0)) {
            done?.();
            return;
        }
        dirty = false;
        MailDrafts.save(draft(), (id, e) => {
            if (id !== "")
                root.draftId = id;
            if (e !== "")
                root.error = e;
            done?.();
        });
    }

    function leave(): void {
        saveNow(() => {
            Mail.reloadThread();
            Mail.refreshList();
            root.closed();
        });
    }

    function send(): void {
        to.commit();
        if (to.invalid.length > 0) {
            error = "Not an address: " + to.invalid.join(", ");
            return;
        }
        autosave.stop();
        sending = true;
        error = "";
        Mail.send(draft(), e => {
            root.sending = false;
            root.error = e;
            if (e === "") {
                MailMove.say("Sent");
                editor.text = "";
                root.dirty = false;
                root.closed();
            }
        });
    }

    Timer {
        id: autosave
        interval: MailDrafts.quiet
        onTriggered: root.saveNow(() => Mail.reloadThread())
    }

    height: col.height + 2 * Look.space.md
    radius: Look.radiusNormal
    color: Theme.surfaceContainer
    border.width: 1
    border.color: Theme.outlineVariant

    Column {
        id: col
        x: Look.space.lg
        y: Look.space.md
        width: root.width - 2 * Look.space.lg
        spacing: Look.space.sm

        Row {
            visible: !Mail.sharing
            spacing: Look.space.sm
            Icon {
                anchors.verticalCenter: parent.verticalCenter
                name: root.mode === "forward" ? "forward" : root.mode === "all" ? "reply_all" : "reply"
                color: Theme.onSurfaceVariant
            }
            Label {
                anchors.verticalCenter: parent.verticalCenter
                role: "bodySmall"
                color: Theme.onSurfaceVariant
                text: "From " + root.from
            }
            AccountChip {
                anchors.verticalCenter: parent.verticalCenter
                account: root.account
            }
            Label {
                anchors.verticalCenter: parent.verticalCenter
                role: "bodySmall"
                color: Theme.outline
                text: root.draftId !== "" && !root.dirty ? "· saved in Drafts" : ""
            }
        }
        AddressField {
            id: to
            // Addresses are hidden while a screen is shared.
            visible: !Mail.sharing
            width: parent.width
            placeholder: "To"
            text: root.recipients.join(", ")
            onEdited: root.touched()
        }
        Rectangle {
            width: parent.width
            height: Math.max(120, editor.implicitHeight + 2 * Look.space.md)
            radius: Look.radiusSmall
            color: Theme.surfaceContainerHigh
            // The whole box is the text: a click anywhere in it types there.
            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.IBeamCursor
                onClicked: {
                    editor.forceActiveFocus();
                    editor.cursorPosition = editor.length;
                }
            }
            TextEdit {
                id: editor
                objectName: "replyBody"
                activeFocusOnTab: true
                x: Look.space.md
                y: Look.space.md
                width: parent.width - 2 * Look.space.md
                height: Math.max(implicitHeight, parent.height - 2 * Look.space.md)
                wrapMode: TextEdit.Wrap
                font.family: Look.fontFamily
                font.pixelSize: Look.type.body.size
                color: Theme.onSurface
                selectionColor: Theme.primaryContainer
                text: root.saved?.text ?? ""
                focus: true
                onTextChanged: root.touched()
                SpellCheck {
                    id: spell
                    language: MailSpell.language
                    check: (l, t, done) => MailSpell.check(l, t, done)
                    suggest: (l, w, done) => MailSpell.suggest(l, w, done)
                    learn: w => MailSpell.learn(w)
                }
                Component.onCompleted: {
                    // A forward starts with whom it goes to.
                    if (root.mode === "forward" && root.recipients.length === 0)
                        to.forceActiveFocus();
                    else {
                        forceActiveFocus();
                        cursorPosition = length;
                    }
                }
                Keys.onPressed: event => {
                    if (event.key === Qt.Key_Period && (event.modifiers & Qt.ControlModifier)) {
                        spell.openAt(editor.cursorPosition);
                        event.accepted = true;
                    } else if ((event.key === Qt.Key_Return || event.key === Qt.Key_Enter) && (event.modifiers & Qt.ControlModifier)) {
                        root.send();
                        event.accepted = true;
                    } else if (event.key === Qt.Key_Escape) {
                        root.leave();
                        event.accepted = true;
                    }
                }
            }
        }
        AttachList {
            id: files
            width: parent.width
            files: root.saved?.attachments ?? []
            onChanged: root.touched()
        }
        Row {
            spacing: Look.space.sm
            Button {
                icon: "send"
                text: root.sending ? "Sending…" : "Send"
                onClicked: root.send()
            }
            Button {
                kind: "tonal"
                text: "Discard"
                onClicked: {
                    autosave.stop();
                    if (root.draftId !== "")
                        MailDrafts.discard(root.draft());
                    editor.text = "";
                    root.dirty = false;
                    root.closed();
                }
            }
            SpellLanguage {
                anchors.verticalCenter: parent.verticalCenter
                language: MailSpell.language
                languages: MailSpell.languages
                installed: MailSpell.installed
                onPicked: l => MailSpell.use(l)
            }
            Label {
                anchors.verticalCenter: parent.verticalCenter
                role: "bodySmall"
                color: root.error !== "" ? Theme.error : Theme.outline
                text: root.error !== "" ? root.error : "Ctrl+Enter sends · Esc keeps it as a draft"
            }
        }
    }

    Component.onCompleted: dirty = false
}
