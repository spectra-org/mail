pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// Accounts and settings: each account, its state, its spellcheck
// language (remembered per account), Remove for the ones added here (the
// config's are locked). Everything else is config (mail.toml).
//   done()
Item {
    id: root

    property string error: ""
    signal done

    StyledFlickable {
        anchors.fill: parent
        contentHeight: col.height + 2 * MailLook.pad
        clip: true

        Column {
            id: col
            x: Math.max(MailLook.pad, (root.width - MailLook.readerMax) / 2)
            y: MailLook.pad * 2
            width: Math.min(MailLook.readerMax, root.width - 2 * MailLook.pad)
            spacing: Look.space.md

            Row {
                spacing: Look.space.md
                Label {
                    role: "headlineLarge"
                    text: "Accounts"
                }
                Button {
                    anchors.verticalCenter: parent.verticalCenter
                    kind: "tonal"
                    size: "sm"
                    icon: "person_add"
                    text: "Add account"
                    onClicked: Mail.page = "add"
                }
            }
            Repeater {
                model: Mail.accounts
                Rectangle {
                    id: card
                    required property var modelData
                    width: col.width
                    height: inner.height + 2 * Look.space.lg
                    radius: Look.radiusNormal
                    color: Theme.surfaceContainer

                    Column {
                        id: inner
                        x: Look.space.lg
                        y: Look.space.lg
                        width: parent.width - 2 * Look.space.lg
                        spacing: Look.space.sm
                        Row {
                            spacing: Look.space.sm
                            AccountChip {
                                anchors.verticalCenter: parent.verticalCenter
                                account: card.modelData
                            }
                            Label {
                                anchors.verticalCenter: parent.verticalCenter
                                role: "bodyStrong"
                                text: card.modelData.address
                            }
                            Icon {
                                visible: card.modelData.managed
                                anchors.verticalCenter: parent.verticalCenter
                                name: "lock"
                                size: Look.icon.sm
                                color: Theme.outline
                            }
                        }
                        Label {
                            role: "bodySmall"
                            color: card.modelData.status === "online" ? Theme.green : card.modelData.status === "connecting" ? Theme.outline : Theme.peach
                            text: (card.modelData.kind === "proton" ? "Proton through Bridge · " : "IMAP · ") + ({
                                    online: "online",
                                    connecting: "connecting…",
                                    offline: "offline",
                                    sign_in: "sign in again",
                                    off: "off"
                                })[card.modelData.status] + (card.modelData.error ? " (" + card.modelData.error + ")" : "") + (card.modelData.pending > 0 ? " · " + card.modelData.pending + " waiting to go out" : "")
                        }
                        Row {
                            spacing: Look.space.sm
                            Field {
                                width: 220
                                icon: "spellcheck"
                                placeholder: "Spellcheck (e.g. en_GB)"
                                text: card.modelData.spellcheck
                                onAccepted: Mail.setPref("spellcheck:" + card.modelData.name, text.trim() === "" ? null : text.trim())
                            }
                            Button {
                                visible: !card.modelData.managed
                                anchors.verticalCenter: parent.verticalCenter
                                kind: "tonal"
                                icon: "delete"
                                text: "Remove"
                                onClicked: MailLink.request({
                                    type: "remove_account",
                                    name: card.modelData.name
                                }, m => root.error = m.error ?? "")
                            }
                        }
                    }
                }
            }
            Label {
                visible: root.error !== ""
                color: Theme.error
                text: root.error
            }
            Button {
                kind: "tonal"
                text: "Back"
                onClicked: root.done()
            }
        }
    }
}
