pragma ComponentBehavior: Bound

import QtQuick
import "../../../../../core"
import "../../../../../modules/mail"
import "../../.."
import "../../../blocks"
import "../.."
import ".."
import "tree.js" as Tree

// The full sidebar: Compose and the fold button. One account (SB1a): its
// one list in Proton's order, its folders, labels and your views; who you
// are in the foot. Two or more (MA1): the unified views, then each account
// folding open to the same list (one open at a time); Accounts in the foot.
//   toggle() (the fold button, `b`)
Rectangle {
    id: root

    signal toggle

    readonly property var one: Mail.accounts.length === 1 ? Mail.accounts[0] : null

    function unfold(name: string): void {
        const f = {};
        for (const a of Mail.accounts)
            f[a.name] = a.name !== name;
        Mail.folded = f;
    }

    color: Theme.surfaceContainerLow

    Row {
        id: top
        x: Look.space.md
        y: Look.space.lg
        spacing: Look.space.sm
        Button {
            width: root.width - 2 * Look.space.md - fold.width - Look.space.sm
            kind: "tonal"
            icon: "edit"
            text: "Compose"
            onClicked: Mail.compose(null)
            Tip {
                text: "New mail (c)"
            }
        }
        IconButton {
            id: fold
            icon: "left_panel_close"
            kind: "plain"
            accessibleName: "Collapse the sidebar (b)"
            onClicked: root.toggle()
            Tip {
                text: "Fold the sidebar (b)"
            }
        }
    }

    StyledFlickable {
        anchors.top: top.bottom
        anchors.topMargin: Look.space.md
        anchors.bottom: foot.top
        anchors.bottomMargin: Look.space.sm
        width: root.width
        contentHeight: tree.height
        clip: true

        Column {
            id: tree
            x: Look.space.md
            width: root.width - 2 * Look.space.md
            spacing: 2

            AccountList {
                visible: !!root.one
                width: tree.width
                account: root.one?.name ?? ""
                one: true
                captions: true
            }
            SideCaption {
                visible: !!root.one && views.views.length > 0
                text: "Views"
            }
            ViewItems {
                id: views
                width: tree.width
                views: root.one ? Tree.userViews(Mail.views) : Mail.views
            }
            SideCaption {
                visible: Mail.accounts.length > 1
                text: "Accounts"
            }
            Repeater {
                model: root.one ? [] : Mail.accounts
                Column {
                    id: acc
                    required property var modelData
                    readonly property bool open: Mail.folded[modelData.name] === false
                    width: tree.width
                    spacing: 2

                    SideItem {
                        width: tree.width
                        dot: MailLook.accountColor(acc.modelData.colour)
                        text: acc.modelData.name
                        count: acc.modelData.unread
                        accent: true
                        trailing: acc.modelData.status === "sign_in" ? "key" : acc.modelData.status === "offline" ? "cloud_off" : acc.open ? "expand_less" : "expand_more"
                        // A drag resting on a folded account unfolds it (DD2).
                        action: acc.modelData.manage?.folders || acc.modelData.manage?.labels ? "add" : ""
                        actionShown: MailBoxes.menuBox?.account === acc.modelData.name && !MailBoxes.menuBox?.id
                        onActed: b => MailBoxes.openMenu({
                                account: acc.modelData.name
                            }, b)
                        spring: !acc.open
                        onSprung: root.unfold(acc.modelData.name)
                        onClicked: acc.open ? root.unfold("") : root.unfold(acc.modelData.name)
                    }
                    AccountList {
                        visible: acc.open
                        width: tree.width
                        account: acc.open ? acc.modelData.name : ""
                        indent: Look.space.lg
                    }
                }
            }
        }
    }

    BoxMenu {
        host: root
    }

    SideFoot {
        id: foot
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Look.space.md
        x: Look.space.md
        width: root.width - 2 * Look.space.md
        account: root.one
    }
}
