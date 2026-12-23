import QtQuick
import QtQuick.Dialogs
import QtCore
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// One mail of a conversation (MR1): folded to a line (avatar, sender,
// snippet, time) when read and not the newest; open: the header, the
// attachments and the body. A click folds or opens it (and fetches its
// body).
//   message; expanded (the reader keeps it); toggled(); reply(all)
Rectangle {
    id: root

    property var message: ({})
    property bool expanded: false
    readonly property bool hidden: Mail.sharing
    // The sender as one of Contacts' people (M19): its name and photo.
    readonly property var contact: (message.contacts ?? {})[(message.from_addr ?? "").toLowerCase()] ?? null
    readonly property string from: MailPeople.shown(contact, message.from_name ?? "", message.from_addr ?? "")
    signal reply(bool all)
    signal toggled

    height: expanded ? full.height + 2 * Look.space.md : Look.control.lg
    radius: Look.radiusNormal
    // A card apart from the pane (MR1): one step darker, a hairline edge.
    color: Look.surfaceColor("low")
    border.width: 1
    border.color: Theme.surfaceContainerHigh

    MouseArea {
        anchors.fill: parent
        enabled: !root.expanded
        cursorShape: Qt.PointingHandCursor
        onClicked: root.toggled()
    }

    Row {
        visible: !root.expanded
        x: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        width: root.width - 2 * Look.space.md
        spacing: Look.space.md
        Avatar {
            anchors.verticalCenter: parent.verticalCenter
            size: MailLook.avatarSmall
            name: root.hidden ? "?" : root.from
            photo: root.contact?.photo ?? ""
        }
        Label {
            anchors.verticalCenter: parent.verticalCenter
            width: 140
            role: "bodyStrong"
            elide: Text.ElideRight
            text: root.hidden ? "Hidden" : root.from
        }
        Label {
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width - 140 - MailLook.avatarSmall - t.width - 3 * Look.space.md
            color: Theme.outline
            elide: Text.ElideRight
            text: root.hidden ? "" : (root.message.draft ? "Draft · " : "") + (root.message.snippet ?? "")
        }
        Label {
            id: t
            anchors.verticalCenter: parent.verticalCenter
            role: "bodySmall"
            color: Theme.outline
            text: MailLook.when(root.message.date ?? 0)
        }
    }

    Column {
        id: full
        visible: root.expanded
        x: Look.space.lg
        y: Look.space.md
        width: root.width - 2 * Look.space.lg
        spacing: Look.space.md

        Item {
            id: head
            width: parent.width
            height: Look.control.md
            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: root.toggled()
            }
            Avatar {
                id: av
                anchors.verticalCenter: parent.verticalCenter
                name: root.hidden ? "?" : root.from
                photo: root.contact?.photo ?? ""
            }
            Column {
                anchors.left: av.right
                anchors.leftMargin: Look.space.md
                anchors.right: when.left
                anchors.rightMargin: Look.space.md
                anchors.verticalCenter: parent.verticalCenter
                Label {
                    id: sender
                    // The address only where it fits whole; else on hover.
                    readonly property string full: root.from + (root.message.from_name ? "  <" + root.message.from_addr + ">" : "")
                    width: parent.width
                    role: "bodyStrong"
                    elide: Text.ElideRight
                    text: root.hidden ? "Hidden while sharing" : fullFits.advanceWidth <= width ? sender.full : senderHover.hovered ? root.message.from_addr ?? "" : root.from

                    TextMetrics {
                        id: fullFits
                        font: sender.font
                        text: sender.full
                    }
                    HoverHandler {
                        id: senderHover
                        cursorShape: Qt.PointingHandCursor
                    }
                    // The contact card (M19 CC1).
                    TapHandler {
                        onTapped: MailPeople.show(root.message.from_addr ?? "", root.message.from_name ?? "", head)
                    }
                }
                PeopleLine {
                    visible: !root.hidden
                    width: parent.width
                    message: root.message
                }
            }
            Label {
                id: when
                anchors.right: rep.left
                anchors.rightMargin: Look.space.sm
                anchors.verticalCenter: parent.verticalCenter
                role: "bodySmall"
                color: Theme.outline
                text: Qt.formatDateTime(new Date((root.message.date ?? 0) * 1000), "ddd d MMM, hh:mm")
            }
            IconButton {
                id: rep
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                size: "sm"
                kind: "plain"
                icon: "reply"
                accessibleName: "Reply"
                onClicked: root.reply(false)
                Tip {
                    text: "Reply (r)"
                }
            }
        }
        // A draft (ours or another client's): continue it where it was written.
        Row {
            visible: root.message.draft === true
            spacing: Look.space.sm
            Chip {
                anchors.verticalCenter: parent.verticalCenter
                kind: "tonal"
                icon: "edit_note"
                text: "Draft"
            }
            Button {
                icon: "edit"
                text: "Continue"
                onClicked: MailDrafts.resume(root.message)
            }
            Button {
                kind: "tonal"
                text: "Discard"
                onClicked: MailDrafts.open(root.message.id, d => {
                    if (d)
                        MailDrafts.discard(d);
                    Mail.reloadThread();
                })
            }
        }
        Flow {
            visible: (root.message.attachments ?? []).length > 0
            width: parent.width
            spacing: Look.space.sm
            Repeater {
                model: root.message.attachments ?? []
                AttachmentChip {
                    required property var modelData
                    required property int index
                    messageId: root.message.id ?? ""
                    part: index
                    attachment: modelData
                }
            }
            Button {
                visible: (root.message.attachments ?? []).length > 1
                height: Look.control.lg
                kind: "tonal"
                icon: "download"
                text: "Save all"
                onClicked: MailFiles.pick("folder", folder.title, "", folder.currentFolder, paths => MailFiles.save(root.message.id, -1, paths[0]), () => folder.open())
            }
            FolderDialog {
                id: folder
                // Without a portal chooser: Qt's own (the native GTK one aborts
                // without GSettings schemas).
                options: FolderDialog.DontUseNativeDialog
                title: "Save all attachments"
                currentFolder: StandardPaths.writableLocation(StandardPaths.DownloadLocation)
                onAccepted: MailFiles.save(root.message.id, -1, selectedFolder)
            }
        }
        MessageBody {
            visible: !root.hidden
            width: parent.width
            message: root.message
        }
    }
}
