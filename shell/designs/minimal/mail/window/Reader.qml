pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."
import "../../../../modules/mail/keys.js" as MailKeys

// The conversation pane (MR1): actions on top (back in a narrow window),
// the subject with its account, the mails oldest first (read ones folded,
// the newest and the unread open), Reply / Reply all / Forward, and the
// inline reply (MC1).
//   back (show the back arrow); backed()
Item {
    id: root

    property bool back: false
    // Room kept at the right of the actions (the window's own buttons).
    property real inset: 0
    property var opened: ({})
    property string replying: ""
    // The newest mail that is not a draft: what Reply answers.
    readonly property var last: {
        const real = Mail.messages.filter(m => !m.draft);
        return real.length > 0 ? real[real.length - 1] : null;
    }
    // A saved reply draft continued here, and the mail it answers.
    property var resumed: null
    property var answered: null
    signal backed

    function isOpen(m: var): bool {
        const o = opened[m.id];
        return o !== undefined ? o : m.id === last?.id || m.unread;
    }
    function toggle(m: var): void {
        const o = Object.assign({}, opened);
        o[m.id] = !isOpen(m);
        opened = o;
        if (o[m.id] && !m.body)
            Mail.body(m.id, undefined, null);
    }
    function reply(mode: string): void {
        if (!last)
            return;
        resumed = null;
        answered = last;
        replying = mode;
    }

    Connections {
        target: Mail
        function onCurrentChanged() {
            root.opened = {};
            root.replying = "";
            root.resumed = null;
        }
        function onReplyDraftChanged() {
            const d = Mail.replyDraft;
            const m = d ? Mail.messages.find(x => x.id === d.reply_to) : null;
            if (!m)
                return;
            Mail.replyDraft = null;
            root.replying = "";
            root.answered = m;
            root.resumed = d;
            root.replying = "reply";
        }
    }

    Label {
        visible: Mail.current === null
        anchors.centerIn: parent
        color: Theme.outline
        text: Mail.rows.length > 0 ? "Pick a conversation (j k, Enter)" : ""
    }

    Item {
        id: bar
        visible: Mail.current !== null
        x: MailLook.pad
        y: Look.space.md
        width: root.width - 2 * MailLook.pad - root.inset
        height: Look.control.md

        IconButton {
            visible: root.back
            kind: "plain"
            icon: "arrow_back"
            accessibleName: "Back (Esc)"
            onClicked: root.backed()
            Tip {
                text: "Back (Esc)"
            }
        }
        Row {
            anchors.right: parent.right
            spacing: Look.space.xs
            Repeater {
                model: [
                    {
                        icon: "archive",
                        name: MailKeys.tip("Archive", "archive", Mail.state.keys),
                        act: () => Mail.moveTo(Mail.threadIds(), "archive")
                    },
                    {
                        icon: "delete",
                        name: MailKeys.tip("Move to trash", "trash", Mail.state.keys),
                        act: () => Mail.moveTo(Mail.threadIds(), "trash")
                    },
                    {
                        icon: "report",
                        name: MailKeys.tip("Spam", "spam", Mail.state.keys),
                        act: () => Mail.moveTo(Mail.threadIds(), "spam")
                    },
                    {
                        icon: "mark_email_unread",
                        name: MailKeys.tip("Mark unread", "unread", Mail.state.keys),
                        act: () => Mail.mark([Mail.current.id], false, undefined)
                    },
                    {
                        icon: "star",
                        name: MailKeys.tip("Star", "star", Mail.state.keys),
                        act: () => Mail.mark([Mail.current.id], undefined, !Mail.current.flagged)
                    }
                ]
                IconButton {
                    id: act
                    required property var modelData
                    kind: "plain"
                    icon: modelData.icon
                    iconFilled: modelData.icon === "star" && (Mail.current?.flagged ?? false)
                    accessibleName: modelData.name
                    onClicked: modelData.act()
                    Tip {
                        text: act.modelData.name
                    }
                }
            }
        }
    }

    StyledFlickable {
        id: flick
        visible: Mail.current !== null
        anchors.top: bar.bottom
        anchors.topMargin: Look.space.sm
        anchors.bottom: parent.bottom
        width: root.width
        contentHeight: col.height + MailLook.pad
        // Up and down only: a wide HTML table must not let a sideways swipe
        // shift the whole conversation off its left edge.
        contentWidth: width
        flickableDirection: Flickable.VerticalFlick
        clip: true

        Column {
            id: col
            // The pane's full width (no reading cap): a mail with a fixed
            // column centres it itself (M15).
            x: MailLook.pad
            width: root.width - 2 * MailLook.pad
            spacing: Look.space.sm

            Row {
                width: parent.width
                spacing: Look.space.sm
                Label {
                    width: Math.min(implicitWidth, parent.width - chip.width - Look.space.sm)
                    role: "headline"
                    wrapMode: Text.Wrap
                    text: Mail.sharing ? "Hidden while sharing" : (Mail.current?.subject || "(no subject)")
                }
                AccountChip {
                    id: chip
                    anchors.verticalCenter: parent.children[0].verticalCenter
                    account: Mail.account(Mail.current?.account ?? "")
                }
            }
            // Its Proton category (M24 CT2a: a press moves it), its labels
            // and the picker's button (M16 LB1a), where the account has them;
            // names are private while sharing.
            Flow {
                visible: !Mail.sharing && (MailLabels.can(Mail.current?.account ?? "") || categoryChip.visible)
                width: parent.width
                spacing: Look.space.xs
                Chip {
                    id: categoryChip
                    visible: (Mail.current?.category ?? "") !== "" && !Mail.outgoingView && MailCategories.of(Mail.current?.account ?? "")
                    kind: "tonal"
                    icon: MailCategories.icon(Mail.current?.category ?? "")
                    text: MailCategories.name(Mail.current?.category ?? "") + "  ▾"
                    Accessible.role: Accessible.Button
                    Accessible.name: "Category " + MailCategories.name(Mail.current?.category ?? "") + ": move to another"
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: MailCategories.menu = !MailCategories.menu
                    }
                }
                LabelChips {
                    labels: MailLabels.current()
                    removable: true
                }
                Chip {
                    id: labelButton
                    kind: "outline"
                    icon: "new_label"
                    text: "Label"
                    Accessible.role: Accessible.Button
                    Accessible.name: "Label (l)"
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: MailLabels.picking = !MailLabels.picking
                    }
                }
            }
            Label {
                role: "bodySmall"
                color: Theme.outline
                bottomPadding: Look.space.sm
                text: Mail.messages.length + (Mail.messages.length === 1 ? " message" : " messages")
            }
            // A count, each mail read by its index: a new answer of the same
            // length (after a mark) updates the cards in place instead of
            // building them, and their HTML, again.
            Repeater {
                model: Mail.messages.length
                MessageCard {
                    required property int index
                    readonly property var modelData: Mail.messages[index] ?? ({})
                    // The draft being edited below is not shown twice.
                    visible: !(modelData.draft && root.replying !== "" && root.resumed?.draft_id === modelData.message_id)
                    width: col.width
                    message: modelData
                    expanded: root.isOpen(modelData)
                    onToggled: root.toggle(modelData)
                    onReply: all => root.reply(all ? "all" : "reply")
                }
            }
            Row {
                visible: root.replying === "" && root.last !== null
                topPadding: Look.space.sm
                spacing: Look.space.sm
                Button {
                    kind: "tonal"
                    icon: "reply"
                    text: "Reply"
                    onClicked: root.reply("reply")
                    Tip {
                        text: "Reply (r)"
                    }
                }
                Button {
                    kind: "tonal"
                    icon: "reply_all"
                    text: "Reply all"
                    onClicked: root.reply("all")
                    Tip {
                        text: "Reply all (a)"
                    }
                }
                Button {
                    kind: "tonal"
                    icon: "forward"
                    text: "Forward"
                    onClicked: root.reply("forward")
                    Tip {
                        text: "Forward (f)"
                    }
                }
            }
            Loader {
                active: root.replying !== ""
                width: col.width
                sourceComponent: ReplyBox {
                    width: col.width
                    mode: root.replying
                    message: root.answered ?? root.last ?? ({})
                    saved: root.resumed
                    onClosed: {
                        root.replying = "";
                        root.resumed = null;
                        root.forceActiveFocus();
                    }
                }
                onLoaded: flick.contentY = Math.max(0, flick.contentHeight - flick.height)
            }
        }
    }

    // Move to another category (M24 CT2a), under its chip.
    CategoryMenu {
        id: categoryMenu
        z: 2
        x: MailCategories.menu ? categoryChip.mapToItem(root, 0, 0).x : 0
        y: MailCategories.menu ? categoryChip.mapToItem(root, 0, categoryChip.height + Look.space.xs).y : 0
    }
    // The label picker (M16 LB1a, `l`).
    LabelPicker {
        z: 2
        // Under its button (the reads keep it there as the layout moves).
        x: MailLabels.picking && labelButton.x + labelButton.parent.x + col.x >= 0 ? labelButton.mapToItem(root, 0, 0).x : 0
        y: MailLabels.picking && labelButton.y + labelButton.parent.y + flick.y - flick.contentY > -1e6 ? labelButton.mapToItem(root, 0, labelButton.height + Look.space.xs).y : 0
        account: Mail.current?.account ?? ""
        on: MailLabels.current()
    }
    Connections {
        target: Mail
        function onCurrentChanged() {
            MailLabels.picking = false;
            MailCategories.menu = false;
        }
    }
}
