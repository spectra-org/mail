import Quickshell
import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// The compose window (MC2): every new mail. From (any identity of any
// account), To, Cc, Subject, the text; the account's signature below.
// Ctrl+Enter sends (into the outbox: it goes once the account is online);
// Esc or Discard closes it.
AppWindow {
    id: win

    property var identity: Mail.identities()[0] ?? null
    property string error: ""
    property bool sending: false

    title: "New mail"
    mode: "float"
    preferred: MailLook.composeSize
    minimum: Qt.size(480, 420)
    onCloseRequested: Mail.composing = false

    function list(s: string): var {
        return s.split(/[,;\s]+/).filter(x => x !== "");
    }

    function send(): void {
        if (!identity)
            return;
        sending = true;
        error = "";
        Mail.send({
            account: identity.account,
            from: identity.address,
            to: list(to.text),
            cc: list(cc.text),
            subject: subject.text,
            text: body.text
        }, e => {
            win.sending = false;
            win.error = e;
            if (e === "")
                Mail.composing = false;
        });
    }

    Rectangle {
        anchors.fill: parent
        color: Look.surfaceColor("normal")

        Column {
            x: MailLook.pad
            y: MailLook.pad
            width: parent.width - 2 * MailLook.pad
            spacing: Look.space.sm

            Label {
                role: "headline"
                bottomPadding: Look.space.sm
                text: "New mail"
            }
            FromPicker {
                visible: !Mail.sharing
                width: parent.width
                identity: win.identity
                onPicked: i => win.identity = i
            }
            Field {
                id: to
                visible: !Mail.sharing
                width: parent.width
                icon: "person"
                placeholder: "To"
                text: (Mail.draft?.to ?? []).join(", ")
                Component.onCompleted: forceActiveFocus()
            }
            Field {
                id: cc
                visible: !Mail.sharing
                width: parent.width
                icon: "group"
                placeholder: "Cc"
            }
            Field {
                id: subject
                width: parent.width
                icon: "subject"
                placeholder: "Subject"
                text: Mail.draft?.subject ?? ""
            }
            Rectangle {
                width: parent.width
                height: win.height - y - 2 * MailLook.pad - Look.control.md - Look.space.xl
                radius: Look.radiusSmall
                color: Theme.surfaceContainerHigh
                StyledFlickable {
                    anchors.fill: parent
                    anchors.margins: Look.space.md
                    contentHeight: body.implicitHeight
                    clip: true
                    TextEdit {
                        id: body
                        width: parent.width
                        wrapMode: TextEdit.Wrap
                        font.family: Look.fontFamily
                        font.pixelSize: Look.type.body.size
                        color: Theme.onSurface
                        selectionColor: Theme.primaryContainer
                        Keys.onPressed: event => {
                            if ((event.key === Qt.Key_Return || event.key === Qt.Key_Enter) && (event.modifiers & Qt.ControlModifier)) {
                                win.send();
                                event.accepted = true;
                            }
                        }
                    }
                }
            }
            Row {
                spacing: Look.space.sm
                topPadding: Look.space.sm
                Button {
                    icon: "send"
                    text: win.sending ? "Sending…" : "Send"
                    onClicked: win.send()
                }
                Button {
                    kind: "tonal"
                    text: "Discard"
                    onClicked: Mail.composing = false
                }
                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    role: "bodySmall"
                    color: win.error !== "" ? Theme.error : Theme.outline
                    text: win.error !== "" ? win.error : (win.identity ? "Ctrl+Enter sends" : "Add an account first")
                }
            }
        }
    }
}
