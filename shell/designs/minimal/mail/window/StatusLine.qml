import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// The window's foot: how the accounts are (synced, offline, sign in,
// waiting to go out) and the main keys.
Rectangle {
    id: root

    readonly property var accounts: Mail.accounts
    readonly property var bad: accounts.filter(a => a.status === "offline" || a.status === "sign_in")
    readonly property int pending: accounts.reduce((s, a) => s + (a.pending ?? 0), 0)

    height: MailLook.footer
    color: Theme.surfaceContainerLow

    Row {
        x: MailLook.pad
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.sm
        Icon {
            anchors.verticalCenter: parent.verticalCenter
            size: Look.icon.sm
            name: !MailLink.connected && MailLink.live ? "cloud_off" : root.bad.length > 0 ? "sync_problem" : "sync"
            color: (!MailLink.connected && MailLink.live) || root.bad.length > 0 ? Theme.peach : Theme.green
        }
        Label {
            anchors.verticalCenter: parent.verticalCenter
            role: "bodySmall"
            color: Theme.onSurfaceVariant
            text: !MailLink.connected && MailLink.live ? "The mail service isn't running" : root.accounts.length === 0 ? "No accounts" : root.bad.length > 0 ? root.bad.map(a => a.name + (a.status === "sign_in" ? ": sign in again" : ": offline")).join(" · ") : root.accounts.every(a => a.status === "online") ? "All accounts synced" : "Syncing…"
        }
        Label {
            visible: root.pending > 0
            anchors.verticalCenter: parent.verticalCenter
            role: "bodySmall"
            color: Theme.outline
            text: "· " + root.pending + " waiting to go out"
        }
    }
    Row {
        anchors.right: parent.right
        anchors.rightMargin: MailLook.pad
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.xs
        visible: root.width > 900
        Repeater {
            model: [["j k", "move"], ["Enter", "open"], ["e", "archive"], ["#", "delete"], ["r", "reply"], ["c", "compose"], ["/", "search"], ["b", "sidebar"]]
            Row {
                required property var modelData
                spacing: Look.space.xs
                rightPadding: Look.space.sm
                KeyCap {
                    anchors.verticalCenter: parent.verticalCenter
                    text: parent.modelData[0]
                }
                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    role: "caption"
                    color: Theme.outline
                    text: parent.modelData[1]
                }
            }
        }
    }
}
