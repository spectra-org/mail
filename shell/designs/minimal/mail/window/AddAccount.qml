import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// Add account (M4, PA1): the address first; autodetect fills in the
// servers (known providers, Thunderbird's ISPDB when on, the domain's
// SRV records) and only what is missing is asked. Proton goes through
// Proton Mail Bridge: its Bridge password, never the Proton one. The
// service signs in once to check before it keeps anything.
//   done()
Item {
    id: root

    property var found: null
    property alias typed: address.text
    property string error: ""
    property bool busy: false
    readonly property bool proton: found?.kind === "proton"
    readonly property bool needsServers: (found?.needs ?? []).indexOf("servers") >= 0
    signal done

    function discover(): void {
        busy = true;
        error = "";
        MailLink.request({
            type: "discover",
            address: address.text.trim()
        }, m => {
            root.busy = false;
            if (m.type === "found") {
                root.found = m.found;
                imapHost.text = m.found.imap?.host ?? "";
                imapPort.text = m.found.imap?.port ?? "";
                smtpHost.text = m.found.smtp?.host ?? "";
                smtpPort.text = m.found.smtp?.port ?? "";
                user.text = m.found.username ?? "";
                password.forceActiveFocus();
            } else {
                root.error = m.error ?? "";
            }
        });
    }

    function add(): void {
        busy = true;
        error = "";
        const acc = {
            name: name.text.trim(),
            kind: found.kind,
            address: address.text.trim()
        };
        if (!proton) {
            acc.imap = {
                host: imapHost.text.trim(),
                port: parseInt(imapPort.text),
                security: found.imap?.security ?? "tls"
            };
            acc.smtp = {
                host: smtpHost.text.trim(),
                port: parseInt(smtpPort.text),
                security: found.smtp?.security ?? "tls"
            };
            if (user.text.trim() !== "" && user.text.trim() !== acc.address)
                acc.username = user.text.trim();
        }
        MailLink.request({
            type: "add_account",
            account: acc,
            password: password.text
        }, m => {
            root.busy = false;
            root.error = m.error ?? "";
            if (root.error === "") {
                password.text = "";
                root.found = null;
                address.text = "";
                root.done();
            }
        });
    }

    StyledFlickable {
        anchors.fill: parent
        contentHeight: col.height + 2 * MailLook.pad
        clip: true

        Column {
            id: col
            x: Math.max(MailLook.pad, (root.width - MailLook.addWidth) / 2)
            y: MailLook.pad * 2
            width: Math.min(MailLook.addWidth, root.width - 2 * MailLook.pad)
            spacing: Look.space.md

            Label {
                role: "headlineLarge"
                text: "Add account"
            }
            Label {
                width: parent.width
                wrapMode: Text.Wrap
                color: Theme.onSurfaceVariant
                text: "Your address first: Mail finds the servers and asks only for what it can't find."
            }
            Field {
                id: address
                width: parent.width
                icon: "alternate_email"
                placeholder: "you@example.org"
                submitIcon: "arrow_forward"
                onAccepted: root.discover()
                Component.onCompleted: forceActiveFocus()
            }
            Column {
                visible: root.found !== null
                width: parent.width
                spacing: Look.space.md

                Row {
                    spacing: Look.space.sm
                    Chip {
                        kind: "accent"
                        icon: root.proton ? "lock" : "dns"
                        text: root.found?.provider || (root.proton ? "Proton Mail" : "IMAP and SMTP")
                    }
                    Chip {
                        kind: "outline"
                        text: ({
                                known: "Known provider",
                                ispdb: "From Thunderbird's list",
                                autoconfig: "From the domain",
                                srv: "From the domain's DNS",
                                guess: "A guess"
                            })[root.found?.source ?? ""] ?? ""
                    }
                }
                Label {
                    visible: (root.found?.note ?? "") !== ""
                    width: parent.width
                    wrapMode: Text.Wrap
                    color: Theme.onSurfaceVariant
                    text: root.found?.note ?? ""
                }
                Label {
                    visible: root.proton
                    width: parent.width
                    wrapMode: Text.Wrap
                    role: "bodySmall"
                    color: Theme.outline
                    text: "Proton Mail Bridge must be running and signed in. First time: run `protonmail-bridge --cli` in a terminal, then `login`; `info` shows the Bridge password for this address."
                }
                Column {
                    visible: !root.proton && (root.needsServers || root.found?.source === "guess")
                    width: parent.width
                    spacing: Look.space.sm
                    Label {
                        role: "label"
                        color: Theme.onSurfaceVariant
                        text: "Servers"
                    }
                    Row {
                        spacing: Look.space.sm
                        Field {
                            id: imapHost
                            width: col.width - 100 - Look.space.sm
                            icon: "download"
                            placeholder: "IMAP server"
                        }
                        Field {
                            id: imapPort
                            width: 100
                            placeholder: "993"
                        }
                    }
                    Row {
                        spacing: Look.space.sm
                        Field {
                            id: smtpHost
                            width: col.width - 100 - Look.space.sm
                            icon: "upload"
                            placeholder: "SMTP server"
                        }
                        Field {
                            id: smtpPort
                            width: 100
                            placeholder: "465"
                        }
                    }
                    Field {
                        id: user
                        width: parent.width
                        icon: "person"
                        placeholder: "User name (the address if empty)"
                    }
                }
                Field {
                    id: name
                    width: parent.width
                    icon: "badge"
                    placeholder: "Name in Mail (e.g. Work)"
                }
                Field {
                    id: password
                    width: parent.width
                    icon: "key"
                    password: true
                    placeholder: root.proton ? "Bridge password" : "Password or app password"
                    onAccepted: root.add()
                }
                Row {
                    spacing: Look.space.sm
                    Button {
                        icon: "check"
                        text: root.busy ? "Checking…" : "Add"
                        onClicked: root.add()
                    }
                    Button {
                        kind: "tonal"
                        text: "Cancel"
                        onClicked: {
                            root.found = null;
                            root.done();
                        }
                    }
                }
            }
            Label {
                visible: root.error !== ""
                width: parent.width
                wrapMode: Text.Wrap
                color: Theme.error
                text: root.error
            }
        }
    }
}
