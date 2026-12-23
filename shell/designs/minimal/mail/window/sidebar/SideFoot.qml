import QtQuick
import "../../../../../core"
import "../../../../../modules/mail"
import "../../.."
import "../../../blocks"
import "../.."

// The sidebar's foot: who you are with one account (its dot, name and
// address; SB1a), else the Accounts row. Either opens the accounts page
// (add, sign in, settings per account). Sync news (MB1a: offline, a
// sign-in, mail waiting to go out) only while there is some: in place of
// the address with one account, a quiet line over Accounts with more.
//   account (one account's entry, or null), width
Item {
    id: root

    property var account: null
    readonly property bool shown: Mail.page === "accounts"
    readonly property var news: MailAccounts.news

    component News: Row {
        id: line
        property real room: 0
        spacing: Look.space.xs
        Icon {
            anchors.verticalCenter: parent.verticalCenter
            name: root.news.icon
            size: Look.icon.sm
            color: root.news.warn ? Theme.error : Theme.outline
        }
        Label {
            id: words
            anchors.verticalCenter: parent.verticalCenter
            width: Math.min(implicitWidth, line.room - Look.icon.sm - Look.space.xs)
            role: "caption"
            elide: Text.ElideRight
            color: root.news.warn ? Theme.error : Theme.outline
            text: root.news.text
        }
    }

    implicitHeight: account ? Look.control.lg : Look.control.sm + (several.visible ? several.height + Look.space.xs : 0)

    News {
        id: several
        visible: !root.account && root.news.text !== ""
        x: Look.space.md
        room: root.width - 2 * Look.space.md
    }
    SideItem {
        visible: !root.account
        anchors.bottom: parent.bottom
        width: root.width
        icon: "manage_accounts"
        text: "Accounts"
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
            id: who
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
                visible: root.news.text === ""
                width: parent.width
                role: "caption"
                elide: Text.ElideRight
                color: Theme.outline
                text: Mail.sharing ? "Accounts" : root.account?.address ?? ""
            }
            News {
                visible: root.news.text !== ""
                room: who.width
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
