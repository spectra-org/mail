pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// The sidebar (MA1): Compose and the fold button, the unified views and
// your own, then each account folding open to its mailboxes and labels;
// Add account and Settings at the bottom. Slim (the rail, MW1 folded):
// glyphs only, a disc per account.
//   slim; toggle() (the fold button, `b`)
Rectangle {
    id: root

    property bool slim: false
    signal toggle

    color: Theme.surfaceContainerLow

    function accountUnread(name: string): int {
        return Mail.account(name)?.unread ?? 0;
    }

    Column {
        id: top
        x: root.slim ? Look.space.md : Look.space.md
        y: Look.space.lg
        width: root.width - 2 * Look.space.md
        spacing: Look.space.sm

        Row {
            spacing: Look.space.sm
            visible: !root.slim
            Button {
                width: top.width - fold.width - Look.space.sm
                kind: "tonal"
                icon: "edit"
                text: "Compose"
                onClicked: Mail.compose(null)
            }
            IconButton {
                id: fold
                icon: "left_panel_close"
                kind: "plain"
                accessibleName: "Collapse the sidebar (b)"
                onClicked: root.toggle()
            }
        }
        Column {
            visible: root.slim
            spacing: Look.space.sm
            IconButton {
                icon: "left_panel_open"
                kind: "plain"
                accessibleName: "Open the sidebar (b)"
                onClicked: root.toggle()
            }
            IconButton {
                icon: "edit"
                kind: "tonal"
                accessibleName: "Compose (c)"
                onClicked: Mail.compose(null)
            }
        }
    }

    StyledFlickable {
        id: flick
        anchors.top: top.bottom
        anchors.topMargin: Look.space.md
        anchors.bottom: bottom.top
        width: root.width
        contentHeight: tree.height
        clip: true

        Column {
            id: tree
            x: Look.space.md
            width: root.width - 2 * Look.space.md
            spacing: 2

            Repeater {
                model: Mail.views
                SideItem {
                    required property var modelData
                    width: tree.width
                    slim: root.slim
                    icon: modelData.icon
                    text: modelData.name
                    count: modelData.unread
                    accent: modelData.id === "unified:inbox" || modelData.id === "unread"
                    selected: Mail.view === modelData.id
                    onClicked: Mail.show(modelData.id)
                }
            }
            Label {
                visible: !root.slim && Mail.accounts.length > 0
                leftPadding: Look.space.sm
                topPadding: Look.space.md
                bottomPadding: Look.space.xs
                role: "caption"
                font.weight: Look.type.label.weight
                color: Theme.outline
                text: "Accounts"
            }
            Rectangle {
                visible: root.slim
                width: tree.width
                height: Look.space.md
                color: "transparent"
            }
            Repeater {
                model: Mail.accounts
                Column {
                    id: acc
                    required property var modelData
                    readonly property bool open: !root.slim && Mail.folded[modelData.name] === false
                    width: tree.width
                    spacing: 2

                    SideItem {
                        width: tree.width
                        slim: root.slim
                        dot: MailLook.accountColor(acc.modelData.colour)
                        text: acc.modelData.name
                        count: acc.modelData.unread
                        accent: root.slim
                        height: root.slim ? Look.control.md : Look.control.sm
                        trailing: acc.modelData.status === "sign_in" ? "key" : acc.modelData.status === "offline" ? "cloud_off" : acc.open ? "expand_less" : "expand_more"
                        // A drag resting on a folded account unfolds it (DD2).
                        spring: !acc.open && !root.slim
                        onSprung: {
                            const f = Object.assign({}, Mail.folded);
                            f[acc.modelData.name] = false;
                            Mail.folded = f;
                        }
                        onClicked: {
                            if (root.slim) {
                                Mail.show(acc.modelData.name + "/INBOX");
                                return;
                            }
                            const f = Object.assign({}, Mail.folded);
                            f[acc.modelData.name] = acc.open;
                            Mail.folded = f;
                        }
                    }
                    Repeater {
                        model: acc.open ? Mail.mailboxes.filter(b => b.account === acc.modelData.name) : []
                        SideItem {
                            required property var modelData
                            width: tree.width
                            indent: Look.space.lg
                            icon: MailLook.roleIcon(modelData.role, modelData.kind)
                            text: modelData.name
                            count: modelData.role === "inbox" || modelData.role === "custom" ? modelData.unread : 0
                            accent: modelData.role === "inbox"
                            selected: Mail.view === modelData.id
                            dropTo: modelData.id
                            dropAccount: modelData.account
                            onClicked: Mail.show(modelData.id)
                        }
                    }
                }
            }
        }
    }

    Column {
        id: bottom
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Look.space.md
        x: Look.space.md
        width: root.width - 2 * Look.space.md
        spacing: 2

        // Accounts, as in every Spectra app: the accounts page in the main
        // area (add, sign in, settings per account); its state in a word.
        SideItem {
            width: parent.width
            slim: root.slim
            icon: "manage_accounts"
            text: "Accounts"
            note: MailAccounts.note
            warn: MailAccounts.problems.length > 0
            selected: Mail.page === "accounts"
            onClicked: Mail.page = Mail.page === "accounts" ? "" : "accounts"
        }
    }
}
