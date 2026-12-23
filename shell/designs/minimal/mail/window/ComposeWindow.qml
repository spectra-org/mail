import Quickshell
import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."
import "../spell"
import "recipients"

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
    property alias copies: recips.copies
    readonly property alias to: recips.to
    readonly property alias cc: recips.cc
    readonly property alias bcc: recips.bcc
    // Chips that are no address (not the text being typed): Send waits until they are fixed (M22).
    readonly property var invalid: recips.invalid

    title: "New mail"
    mode: "float"
    decorations: MailApp.decorations
    preferred: MailLook.composeSize
    minimum: Qt.size(480, 460)
    onCloseRequested: win.leave()

    Connections {
        target: Mail
        function onComposeRaise() {
            win.hypr.raise();
        }
    }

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
        recips.commit();
        if (invalid.length > 0) {
            error = "Not an address: " + invalid.join(", ");
            return;
        }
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

        // The header's empty space moves the window when the desktop draws no
        // title bar (the buttons end it).
        WindowDragArea {
            width: parent.width
            height: MailLook.pad + head.height
        }

        Column {
            id: col
            x: MailLook.pad
            y: MailLook.pad
            width: parent.width - 2 * MailLook.pad
            spacing: Look.space.sm

            Row {
                id: head
                width: parent.width - (controls.shown ? controls.width + Look.space.md : 0)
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
            ComposeRecipients {
                id: recips
                width: parent.width
                start: win.start
                onTouched: win.touched()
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
                        enabled: win.invalid.length === 0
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
                        color: win.error !== "" || win.invalid.length > 0 ? Theme.error : Theme.outline
                        text: win.error !== "" ? win.error : win.invalid.length > 0 ? "Fix or remove: " + win.invalid.join(", ") : (win.identity ? "Ctrl+Enter sends · Esc keeps it as a draft" : "Add an account first")
                    }
                }
            }
        }
    }

    // A recipient's card, tooltip and Undo of an add (M22, M19).
    ContactCard {
        anchors.fill: parent
        place: "compose"
    }
    PersonToast {
        visible: MailPeople.place === "compose" && (MailPeople.added !== null || MailPeople.error !== "")
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: MailLook.pad + Look.control.md + Look.space.sm
    }
    ChipTip {
        anchors.fill: parent
        place: "compose"
    }

    // The window's own buttons at the header's right end.
    Item {
        x: win.width - MailLook.pad - controls.width
        y: MailLook.pad
        width: controls.width
        height: head.height - head.bottomPadding
        WindowControls {
            id: controls
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    // The fields filled from a draft are not changes.
    Component.onCompleted: dirty = false
}
