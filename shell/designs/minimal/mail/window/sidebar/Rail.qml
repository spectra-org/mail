pragma ComponentBehavior: Bound

import QtQuick
import "../../../../../core"
import "../../../../../modules/mail"
import "../../.."
import "../../../blocks"
import "../.."
import ".."
import "tree.js" as Tree

// The folded sidebar (RL1a), in the full one's order: open, Compose, the
// mailboxes, then (one account) Folders, Labels and Views, each a flyout,
// and the account's dot at the foot; (two or more) the unified views, one
// dot per account (its mailboxes in a flyout), Views, Accounts at the foot.
//   overlay (the item flyouts and tooltips cover), toggle() (the open
//   button, `b`)
Rectangle {
    id: root

    property Item overlay: parent
    signal toggle

    readonly property var one: Mail.accounts.length === 1 ? Mail.accounts[0] : null
    readonly property string name: one?.name ?? ""
    readonly property var system: one ? Tree.system(Mail.mailboxes, Mail.views, name, true) : Mail.views.filter(v => !v.id.startsWith("view:"))
    readonly property var folders: one ? Tree.folders(Mail.mailboxes, name) : []
    readonly property var labels: one ? Tree.labels(Mail.mailboxes, name) : []
    readonly property var views: Tree.userViews(Mail.views)

    function open(button: Item, title: string, content: Component): void {
        flyout.title = title;
        flyout.content = content;
        flyout.show(button);
    }
    function current(list: var): bool {
        return list.some(b => b.id === Mail.view);
    }

    color: Theme.surfaceContainerLow

    component Divider: Rectangle {
        width: Look.control.sm - Look.space.xs
        height: 1
        anchors.horizontalCenter: parent?.horizontalCenter
        color: Theme.surfaceContainerHigh
    }

    Column {
        id: top
        anchors.horizontalCenter: parent.horizontalCenter
        y: Look.space.lg
        spacing: Look.space.sm
        IconButton {
            anchors.horizontalCenter: parent.horizontalCenter
            icon: "left_panel_open"
            kind: "plain"
            accessibleName: "Open the sidebar (b)"
            onClicked: root.toggle()
            Tip {
                text: "Open the sidebar (b)"
                side: "right"
            }
        }
        IconButton {
            anchors.horizontalCenter: parent.horizontalCenter
            icon: "edit"
            kind: "tonal"
            accessibleName: "Compose (c)"
            onClicked: Mail.compose(null)
            Tip {
                text: "New mail (c)"
                side: "right"
            }
        }
    }

    StyledFlickable {
        anchors.top: top.bottom
        anchors.topMargin: Look.space.md
        anchors.bottom: news.visible ? news.top : foot.top
        anchors.bottomMargin: Look.space.sm
        width: root.width
        contentHeight: places.height
        clip: true

        Column {
            id: places
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: Look.space.xs

            Repeater {
                model: root.system
                RailButton {
                    overlay: root.overlay
                    required property var modelData
                    readonly property bool box: modelData.role !== undefined
                    icon: box ? MailLook.roleIcon(modelData.role, modelData.kind) : modelData.icon
                    text: modelData.id === "unified:inbox" ? "All inboxes" : modelData.name
                    count: box ? Tree.count(modelData) : modelData.unread
                    muted: box ? Tree.muted(modelData) : modelData.id === "unified:drafts"
                    selected: box ? Tree.selected(modelData, Mail.view, true) : Mail.view === modelData.id
                    onClicked: Mail.show(modelData.id)
                }
            }
            Divider {
                visible: root.folders.length + root.labels.length + root.views.length > 0 || !root.one
            }
            RailButton {
                id: folderButton
                overlay: root.overlay
                objectName: "railFolders"
                visible: root.folders.length > 0
                icon: "folder"
                text: "Folders"
                count: Tree.sum(root.folders)
                tip: root.folders.map(b => b.name).join(", ")
                selected: root.current(root.folders)
                onClicked: root.open(folderButton, "Folders", folderList)
            }
            RailButton {
                id: labelButton
                overlay: root.overlay
                visible: root.labels.length > 0
                icon: "label"
                text: "Labels"
                count: Tree.sum(root.labels)
                tip: root.labels.map(b => b.name).join(", ")
                selected: root.current(root.labels)
                onClicked: root.open(labelButton, "Labels", labelList)
            }
            Repeater {
                model: root.one ? [] : Mail.accounts
                RailButton {
                    id: acc
                    overlay: root.overlay
                    required property var modelData
                    avatar: MailLook.accountColor(modelData.colour)
                    text: modelData.name
                    count: modelData.unread
                    warn: modelData.status === "sign_in" || modelData.status === "offline"
                    tip: warn ? (modelData.status === "offline" ? "offline" : "sign in") : (count > 0 ? count + " unread · " : "") + "its folders"
                    selected: Mail.mailboxes.some(b => b.account === modelData.name && b.id === Mail.view)
                    onClicked: {
                        picked.account = modelData.name;
                        root.open(acc, modelData.name, accountFlyout);
                    }
                }
            }
            Divider {
                visible: !root.one && root.views.length > 0
            }
            RailButton {
                id: viewButton
                overlay: root.overlay
                visible: root.views.length > 0
                icon: "filter_list"
                text: "Views"
                count: Tree.sum(root.views)
                tip: root.views.map(v => v.name).join(", ")
                selected: root.current(root.views)
                onClicked: root.open(viewButton, "Views", viewList)
            }
        }
    }

    // Sync news (MB1a): a glyph over the foot while there is some.
    RailButton {
        id: news
        overlay: root.overlay
        visible: MailAccounts.news.text !== ""
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: foot.top
        anchors.bottomMargin: Look.space.xs
        icon: MailAccounts.news.icon
        tint: MailAccounts.news.warn ? Theme.error : Theme.outline
        text: MailAccounts.news.text
        tip: ""
        onClicked: Mail.page = Mail.page === "accounts" ? "" : "accounts"
    }

    RailButton {
        id: foot
        overlay: root.overlay
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Look.space.md
        icon: "manage_accounts"
        avatar: root.one ? MailLook.accountColor(root.one.colour) : "transparent"
        text: root.one ? root.one.name : "Accounts"
        warn: MailAccounts.problems.length > 0
        tip: MailAccounts.note !== "" ? MailAccounts.note : "accounts"
        selected: Mail.page === "accounts"
        onClicked: Mail.page = Mail.page === "accounts" ? "" : "accounts"
    }

    Flyout {
        id: flyout
        host: root.overlay
    }
    Component {
        id: folderList
        AccountList {
            width: parent?.width ?? 0
            account: root.name
            one: true
            parts: ["folders"]
        }
    }
    Component {
        id: labelList
        AccountList {
            width: parent?.width ?? 0
            account: root.name
            one: true
            parts: ["labels"]
        }
    }
    Component {
        id: viewList
        ViewItems {
            width: parent?.width ?? 0
            views: root.views
        }
    }
    QtObject {
        id: picked
        property string account: ""
    }
    Component {
        id: accountFlyout
        AccountList {
            width: parent?.width ?? 0
            account: picked.account
            captions: true
        }
    }
}
