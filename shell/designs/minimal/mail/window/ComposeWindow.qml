import Quickshell
import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."
import "../spell"

// The compose window (MC2): every new mail, and a saved new-mail draft
// continued. From (any identity of any account), To, Cc, Bcc (with
// completion), Subject, the text, files; the account's signature is added
// when it goes. Saved as a draft while you type (MailDrafts.quiet after
// the last key); closing keeps the draft, Discard drops it (Undo, z).
// Ctrl+Enter sends.
AppWindow {
    id: win

    readonly property var start: Mail.draft ?? ({})
    property var identity: {
        const all = Mail.identities();
        return all.find(i => i.address === start.from && i.account === start.account) ?? all[0] ?? null;
    }
    property string draftId: start.draft_id ?? ""
    property string error: ""
    property bool sending: false
    property bool dirty: false
    property bool copies: (start.cc ?? []).length > 0 || (start.bcc ?? []).length > 0

    title: "New mail"
    mode: "float"
    preferred: MailLook.composeSize
    minimum: Qt.size(480, 460)
    onCloseRequested: win.leave()

    function draft(): var {
        return {
            account: identity?.account ?? "",
            from: identity?.address ?? "",
            to: to.addresses,
            cc: cc.addresses,
            bcc: bcc.addresses,
            groups: to.groups.concat(cc.groups, bcc.groups),
            subject: subject.text,
            text: body.text,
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
        const empty = to.text.trim() === "" && to.groups.length === 0 && subject.text.trim() === "" && body.text.trim() === "" && files.files.length === 0;
        if (!identity || !dirty || empty) {
            done?.();
            return;
        }
        dirty = false;
        MailDrafts.save(draft(), (id, e) => {
            if (id !== "")
                win.draftId = id;
            if (e !== "")
                win.error = e;
            done?.();
        });
    }

    // Closing keeps what was written as a draft.
    function leave(): void {
        const had = dirty || draftId !== "";
        saveNow(() => {
            if (had && win.draftId !== "")
                MailMove.say("Draft saved");
            Mail.refreshList();
            Mail.composing = false;
        });
    }

    function discard(): void {
        autosave.stop();
        const d = draft();
        if (draftId !== "")
            MailDrafts.discard(d);
        Mail.composing = false;
    }

    function send(): void {
        if (!identity)
            return;
        autosave.stop();
        sending = true;
        error = "";
        Mail.send(draft(), e => {
            win.sending = false;
            win.error = e;
            if (e === "") {
                MailMove.say("Sent");
                Mail.refreshList();
                Mail.composing = false;
            }
        });
    }

    Timer {
        id: autosave
        interval: MailDrafts.quiet
        onTriggered: win.saveNow(null)
    }

    Rectangle {
        anchors.fill: parent
        color: Look.surfaceColor("normal")

        Keys.onPressed: event => {
            if ((event.key === Qt.Key_Return || event.key === Qt.Key_Enter) && (event.modifiers & Qt.ControlModifier)) {
                win.send();
                event.accepted = true;
            } else if (event.key === Qt.Key_Escape) {
                win.leave();
                event.accepted = true;
            }
        }

        Column {
            id: col
            x: MailLook.pad
            y: MailLook.pad
            width: parent.width - 2 * MailLook.pad
            spacing: Look.space.sm

            Row {
                width: parent.width
                bottomPadding: Look.space.sm
                Label {
                    width: parent.width - saved.width
                    role: "headline"
                    text: win.draftId !== "" ? "Draft" : "New mail"
                }
                Label {
                    id: saved
                    anchors.bottom: parent.bottom
                    anchors.bottomMargin: Look.space.sm
                    role: "bodySmall"
                    color: Theme.outline
                    text: win.dirty ? "" : (win.draftId !== "" ? "Saved in Drafts" : "")
                }
            }
            FromPicker {
                visible: !Mail.sharing
                width: parent.width
                identity: win.identity
                onPicked: i => {
                    win.identity = i;
                    win.touched();
                }
            }
            Row {
                visible: !Mail.sharing
                width: parent.width
                spacing: Look.space.sm
                AddressField {
                    id: to
                    field: "to"
                    width: parent.width - (win.copies ? 0 : more.width + Look.space.sm)
                    icon: "person"
                    placeholder: "To"
                    text: (win.start.to ?? []).join(", ")
                    onEdited: win.touched()
                    Component.onCompleted: {
                        forceActiveFocus();
                        if (win.start.group)
                            addGroup(win.start.group);
                    }
                }
                Button {
                    id: more
                    visible: !win.copies
                    kind: "plain"
                    text: "Cc Bcc"
                    onClicked: win.copies = true
                }
            }
            AddressField {
                id: cc
                field: "cc"
                visible: win.copies && !Mail.sharing
                width: parent.width
                icon: "group"
                placeholder: "Cc"
                text: (win.start.cc ?? []).join(", ")
                onEdited: win.touched()
            }
            AddressField {
                id: bcc
                field: "bcc"
                visible: win.copies && !Mail.sharing
                width: parent.width
                icon: "visibility_off"
                placeholder: "Bcc"
                text: (win.start.bcc ?? []).join(", ")
                onEdited: win.touched()
            }
            Field {
                id: subject
                width: parent.width
                icon: "subject"
                placeholder: "Subject"
                text: win.start.subject ?? ""
                onTextChanged: win.touched()
            }
            Rectangle {
                id: box
                width: parent.width
                height: Math.max(120, win.height - y - 2 * MailLook.pad - foot.height - Look.space.sm)
                radius: Look.radiusSmall
                color: Theme.surfaceContainerHigh
                // The whole box is the text: a click anywhere in it types there.
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.IBeamCursor
                    onClicked: {
                        body.forceActiveFocus();
                        body.cursorPosition = body.length;
                    }
                }
                StyledFlickable {
                    id: flick
                    anchors.fill: parent
                    anchors.margins: Look.space.md
                    contentHeight: body.height
                    clip: true
                    TextEdit {
                        id: body
                        objectName: "composeBody"
                        activeFocusOnTab: true
                        width: flick.width
                        height: Math.max(implicitHeight, flick.height)
                        wrapMode: TextEdit.Wrap
                        font.family: Look.fontFamily
                        font.pixelSize: Look.type.body.size
                        color: Theme.onSurface
                        selectionColor: Theme.primaryContainer
                        text: win.start.text ?? ""
                        onTextChanged: win.touched()
                        SpellCheck {
                            id: spell
                            language: MailSpell.language
                            check: (l, t, done) => MailSpell.check(l, t, done)
                            suggest: (l, w, done) => MailSpell.suggest(l, w, done)
                            learn: w => MailSpell.learn(w)
                        }
                        Keys.onPressed: event => {
                            if (event.key === Qt.Key_Period && (event.modifiers & Qt.ControlModifier)) {
                                spell.openAt(body.cursorPosition);
                                event.accepted = true;
                                return;
                            }
                            if ((event.key === Qt.Key_Return || event.key === Qt.Key_Enter) && (event.modifiers & Qt.ControlModifier)) {
                                win.send();
                                event.accepted = true;
                            }
                        }
                    }
                }
            }
            Column {
                id: foot
                width: parent.width
                spacing: Look.space.sm
                AttachList {
                    id: files
                    width: parent.width
                    files: win.start.attachments ?? []
                    onChanged: win.touched()
                }
                Row {
                    spacing: Look.space.sm
                    Button {
                        icon: "send"
                        text: win.sending ? "Sending…" : "Send"
                        onClicked: win.send()
                    }
                    Button {
                        kind: "tonal"
                        text: "Discard"
                        onClicked: win.discard()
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
                        color: win.error !== "" ? Theme.error : Theme.outline
                        text: win.error !== "" ? win.error : (win.identity ? "Ctrl+Enter sends · Esc keeps it as a draft" : "Add an account first")
                    }
                }
            }
        }
    }

    // The fields filled from a draft are not changes.
    Component.onCompleted: dirty = false
}
