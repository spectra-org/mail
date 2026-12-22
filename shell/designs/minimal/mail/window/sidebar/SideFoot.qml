import QtQuick
import "../../../../../core"
import "../../../../../modules/mail"
import "../../.."
import "../../../blocks"
import "../.."

// The sidebar's foot: who you are with one account (its dot, name and
// address; SB1a), else the Accounts row. Either opens the accounts page
// (add, sign in, settings per account); a problem shows in a word, in red.
//   account (one account's entry, or null), width
Item {
    id: root

    property var account: null
    readonly property bool shown: Mail.page === "accounts"

    implicitHeight: account ? Look.control.lg : Look.control.sm

    SideItem {
        visible: !root.account
        width: root.width
        icon: "manage_accounts"
        text: "Accounts"
        note: MailAccounts.note
        warn: MailAccounts.problems.length > 0
        selected: root.shown
        onClicked: Mail.page = root.shown ? "" : "accounts"
    }
    ListRow {
        visible: !!root.account
        width: root.width
        height: Look.control.lg
        radius: Look.radiusSmall
        selected: root.shown
        Accessible.name: "Accounts: " + (root.account?.name ?? "")
        onClicked: Mail.page = root.shown ? "" : "accounts"

        Rectangle {
            id: disc
            x: Look.space.sm
            anchors.verticalCenter: parent.verticalCenter
            width: MailLook.avatarSmall
            height: width
            radius: Look.radiusFull
            color: MailLook.accountColor(root.account?.colour ?? "")
            Label {
                anchors.centerIn: parent
                role: "label"
                color: Look.onColour(disc.color)
                text: (root.account?.name ?? "").slice(0, 1).toUpperCase()
            }
        }
        Column {
            anchors.left: disc.right
            anchors.leftMargin: Look.space.md
            anchors.right: more.left
            anchors.rightMargin: Look.space.sm
            anchors.verticalCenter: parent.verticalCenter
            Label {
                width: parent.width
                role: "bodyStrong"
                elide: Text.ElideRight
                text: root.account?.name ?? ""
            }
            // The address stays out of a shared screen.
            Label {
                width: parent.width
                role: "caption"
                elide: Text.ElideRight
                color: MailAccounts.problems.length > 0 ? Theme.error : Theme.outline
                text: MailAccounts.note !== "" ? MailAccounts.note : Mail.sharing ? "Accounts" : root.account?.address ?? ""
            }
        }
        Icon {
            id: more
            anchors.right: parent.right
            anchors.rightMargin: Look.space.sm
            anchors.verticalCenter: parent.verticalCenter
            name: "unfold_more"
            size: Look.icon.md
            color: Theme.outline
        }
    }
}
