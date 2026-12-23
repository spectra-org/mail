import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// A conversation in the list (MW1): the avatar, sender (bold while
// unread, a dot), the count, the time; the subject with its marks and the
// account chip; the snippet. While a screen is shared: no sender, subject
// or snippet.
//   row (a `list` row); picked (open or selected: the tint); now;
//   clicked(); actions (M20: the quick actions over the date, while it
//   fits); pointed (read: hovered)
ListRow {
    id: root

    property var row: ({})
    property var now: new Date()
    readonly property bool hidden: Mail.sharing
    // Sent and Drafts show whom it goes to.
    readonly property bool outgoing: !!row.to && Mail.outgoingView
    property bool actions: false
    property bool picked: false
    readonly property alias pointed: hover.hovered
    // The person shown as one of Contacts' people (M19 CR1): name and photo.
    readonly property var contact: (outgoing ? row.to_contact : row.contact) ?? null
    readonly property string from: outgoing ? (contact ? contact.name + (row.to.match(/ \+\d+$/)?.[0] ?? "") : row.to) : MailPeople.shown(contact, row.from_name ?? "", row.from_addr ?? "")

    height: MailLook.row
    // The hover layer stays while the pointer is on a quick action.
    lit: hover.hovered
    radius: Look.radiusSmall
    Accessible.name: hidden ? "A mail" : from + ", " + row.subject

    HoverHandler {
        id: hover
    }
    // The tint at once, not ListRow's fade (its `selected` stays off): `j`
    // moves a row a press, and a fade trailed the row's buttons.
    selected: false
    Rectangle {
        objectName: "rowTint"
        visible: root.picked
        anchors.fill: parent
        radius: root.radius
        color: Theme.secondaryContainer
    }
    // Over the list's drag area (z), on the right edge; only while 120 px
    // of the sender and subject stay in view. Built only while shown: a
    // row is built often (the list scrolls), its buttons seldom.
    Loader {
        z: 1
        active: root.actions
        visible: active && x - av.x - av.width - Look.space.md >= 120
        anchors.right: parent.right
        height: parent.height
        sourceComponent: RowActions {
            height: root.height
            row: root.row
            selected: root.picked
            radius: root.radius
        }
    }

    Avatar {
        id: av
        x: Look.space.md
        y: Look.space.md
        name: root.hidden ? "?" : root.from
        photo: root.contact?.photo ?? ""
    }
    Column {
        anchors.left: av.right
        anchors.leftMargin: Look.space.md
        anchors.right: parent.right
        anchors.rightMargin: Look.space.md
        y: Look.space.sm + 2
        spacing: 2

        Item {
            width: parent.width
            height: Look.type.body.size + Look.space.sm
            Rectangle {
                id: ud
                visible: root.row.unread ?? false
                anchors.verticalCenter: parent.verticalCenter
                width: visible ? MailLook.dot : 0
                height: MailLook.dot
                radius: Look.radiusFull
                color: Theme.primary
            }
            Label {
                id: from
                anchors.left: ud.right
                anchors.leftMargin: ud.visible ? Look.space.sm : 0
                anchors.verticalCenter: parent.verticalCenter
                width: Math.min(implicitWidth, parent.width - time.width - cnt.width - Look.space.xl)
                role: root.row.unread ? "bodyStrong" : "body"
                elide: Text.ElideRight
                text: root.hidden ? "Hidden while sharing" : (root.outgoing ? "To " : "") + root.from
            }
            Label {
                id: cnt
                anchors.left: from.right
                anchors.leftMargin: Look.space.sm
                anchors.verticalCenter: parent.verticalCenter
                role: "label"
                color: Theme.outline
                text: (root.row.count ?? 1) > 1 ? root.row.count : ""
            }
            Label {
                id: time
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                role: "bodySmall"
                tabular: true
                color: root.row.unread ? Theme.primary : Theme.outline
                text: MailLook.when(root.row.date ?? 0, root.now)
            }
        }
        Item {
            width: parent.width
            height: MailLook.chip
            Label {
                anchors.left: parent.left
                anchors.right: labs.left
                anchors.rightMargin: Look.space.sm
                anchors.verticalCenter: parent.verticalCenter
                role: root.row.unread ? "bodyStrong" : "body"
                color: root.row.unread ? Theme.onSurface : Theme.onSurfaceVariant
                elide: Text.ElideRight
                text: root.hidden ? "" : (root.row.subject || "(no subject)")
            }
            // Its labels (M16 LB1a); names are private while sharing.
            LabelChips {
                id: labs
                anchors.right: marks.left
                anchors.rightMargin: labels.length > 0 ? Look.space.sm : 0
                anchors.verticalCenter: parent.verticalCenter
                visible: !root.hidden
                labels: root.hidden ? [] : (root.row.labels ?? [])
                max: 2
            }
            Row {
                id: marks
                anchors.right: chip.left
                anchors.rightMargin: Look.space.sm
                anchors.verticalCenter: parent.verticalCenter
                spacing: Look.space.xs
                Icon {
                    visible: root.row.attachments ?? false
                    name: "attach_file"
                    size: Look.icon.sm
                    color: Theme.outline
                }
                Icon {
                    visible: root.row.flagged ?? false
                    name: "star"
                    filled: true
                    size: Look.icon.sm
                    color: Theme.yellow
                }
            }
            AccountChip {
                id: chip
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                visible: Mail.accounts.length > 1
                account: Mail.account(root.row.account ?? "")
            }
        }
        Label {
            width: parent.width
            role: "bodySmall"
            color: Theme.outline
            elide: Text.ElideRight
            maximumLineCount: 1
            text: root.hidden ? "" : (root.row.snippet ?? "")
        }
    }
}
