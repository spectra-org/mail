import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// The inline reply (MC1): under the conversation, for replies and
// forwards only (a new mail gets the compose window). From the identity
// the mail came to; Ctrl+Enter sends, Esc closes it (asks nothing: the
// text stays until the conversation changes).
//   mode: "reply" | "all" | "forward"; message (the one answered);
//   closed()
Rectangle {
    id: root

    property string mode: "reply"
    property var message: ({})
    property string error: ""
    property bool sending: false
    readonly property var account: Mail.account(message.account ?? "")
    readonly property var mine: account?.identities ?? []
    readonly property string from: {
        const to = (message.to ?? []).concat(message.cc ?? []).join(" ").toLowerCase();
        return mine.find(i => to.indexOf(i.toLowerCase()) >= 0) ?? account?.address ?? "";
    }
    readonly property var recipients: {
        if (mode === "forward")
            return [];
        const out = [message.from_addr];
        if (mode === "all")
            for (const a of (message.to ?? []).concat(message.cc ?? [])) {
                const addr = a.indexOf("<") >= 0 ? a.slice(a.indexOf("<") + 1, a.indexOf(">")) : a;
                if (mine.every(i => i.toLowerCase() !== addr.toLowerCase()) && out.indexOf(addr) < 0)
                    out.push(addr);
            }
        return out;
    }
    signal closed

    function send(): void {
        sending = true;
        error = "";
        Mail.send({
            account: message.account,
            from: from,
            to: to.text.split(/[,;\s]+/).filter(s => s !== ""),
            subject: "",
            text: editor.text,
            reply_to: mode === "forward" ? "" : message.id,
            forward_of: mode === "forward" ? message.id : ""
        }, e => {
            root.sending = false;
            root.error = e;
            if (e === "") {
                editor.text = "";
                root.closed();
            }
        });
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
        }
        Field {
            id: to
            // Addresses are hidden while a screen is shared.
            visible: !Mail.sharing
            width: parent.width
            icon: "person"
            placeholder: "To"
            text: root.recipients.join(", ")
        }
        Rectangle {
            width: parent.width
            height: Math.max(120, editor.implicitHeight + 2 * Look.space.md)
            radius: Look.radiusSmall
            color: Theme.surfaceContainerHigh
            TextEdit {
                id: editor
                x: Look.space.md
                y: Look.space.md
                width: parent.width - 2 * Look.space.md
                wrapMode: TextEdit.Wrap
                font.family: Look.fontFamily
                font.pixelSize: Look.type.body.size
                color: Theme.onSurface
                selectionColor: Theme.primaryContainer
                focus: true
                Component.onCompleted: forceActiveFocus()
                Keys.onPressed: event => {
                    if ((event.key === Qt.Key_Return || event.key === Qt.Key_Enter) && (event.modifiers & Qt.ControlModifier)) {
                        root.send();
                        event.accepted = true;
                    } else if (event.key === Qt.Key_Escape) {
                        root.closed();
                        event.accepted = true;
                    }
                }
            }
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
                    editor.text = "";
                    root.closed();
                }
            }
            Label {
                anchors.verticalCenter: parent.verticalCenter
                role: "bodySmall"
                color: root.error !== "" ? Theme.error : Theme.outline
                text: root.error !== "" ? root.error : "Ctrl+Enter sends"
            }
        }
    }
}
