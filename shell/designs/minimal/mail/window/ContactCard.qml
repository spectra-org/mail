import QtQuick
import QtQuick.Layouts
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// The contact card (M19 CC1): a 320 px floating popover (Surface, shadowed)
// below the header of the mail whose sender or recipient was pressed, left-
// aligned with it, kept inside the window. A contact: its photo, name,
// company, every address with this mail's marked, Write, Copy, Mail from,
// Open in Contacts. A stranger: Add to contacts, Add to existing (a
// search over Contacts' people). Without Contacts: Write, Copy, Mail from.
// Esc or a press outside closes it. Fills its parent (the window's view).
Item {
    id: root

    // The window it is in (MailPeople.place).
    property string place: "view"
    readonly property alias box: card
    readonly property var p: MailPeople.person ?? ({})
    readonly property bool known: p.known === true
    readonly property string name: known ? p.name : (MailPeople.headerName || MailPeople.address)
    readonly property point anchorAt: parent ? parent.mapFromItem(null, MailPeople.at.x, MailPeople.at.y) : Qt.point(0, 0)

    visible: MailPeople.open && MailPeople.place === place && !Mail.sharing
    // Esc closes it wherever the focus was; the view gets the keys back.
    onVisibleChanged: {
        if (visible)
            forceActiveFocus();
        else if (activeFocus)
            parent.forceActiveFocus();
    }
    Keys.onEscapePressed: MailPeople.close()

    // A press outside closes it.
    MouseArea {
        anchors.fill: parent
        onPressed: MailPeople.close()
    }

    Surface {
        id: card
        readonly property int gap: Look.space.xs
        readonly property real below: root.anchorAt.y + MailPeople.at.height + gap
        width: MailLook.card
        height: body.implicitHeight + 2 * Look.space.md
        x: Math.max(Look.space.sm, Math.min(root.anchorAt.x, root.width - width - Look.space.sm))
        // Below the name; above it where below would leave the window.
        y: Math.max(Look.space.sm, below + height <= root.height - Look.space.sm ? below : root.anchorAt.y - height - gap)
        radius: Look.radiusNormal
        level: "high"
        floating: true

        // Presses on the card stay on it.
        MouseArea {
            anchors.fill: parent
        }

        ColumnLayout {
            id: body
            x: Look.space.md
            y: Look.space.md
            width: parent.width - 2 * Look.space.md
            spacing: Look.space.sm

            // Head: photo, name, the second line.
            RowLayout {
                Layout.fillWidth: true
                Layout.margins: Look.space.xs
                spacing: Look.space.md
                Avatar {
                    size: MailLook.cardAvatar
                    name: root.name
                    photo: root.known ? (root.p.photo ?? "") : ""
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 2
                    Label {
                        Layout.fillWidth: true
                        role: "title"
                        elide: Text.ElideRight
                        text: root.name
                    }
                    Label {
                        Layout.fillWidth: true
                        role: "bodySmall"
                        color: Theme.outline
                        elide: Text.ElideRight
                        text: root.known ? [root.p.company, root.p.title].filter(s => !!s).join(" · ") : MailPeople.offered ? "Not in your contacts" : MailPeople.address
                    }
                }
            }

            ContactCardAddresses {
                visible: MailPeople.mode === "card" && (root.known || MailPeople.offered)
                Layout.fillWidth: true
                person: root.p
                address: MailPeople.address
            }
            Label {
                visible: MailPeople.mode === "card" && root.known && MailPeople.headerName !== "" && MailPeople.headerName !== root.p.name
                Layout.fillWidth: true
                Layout.leftMargin: Look.space.md
                role: "bodySmall"
                color: Theme.onSurfaceVariant
                elide: Text.ElideRight
                text: "Sent as “" + MailPeople.headerName + "”"
            }

            Rectangle {
                Layout.fillWidth: true
                Layout.preferredHeight: 1
                color: Theme.surfaceContainerHighest
            }

            ContactCardActions {
                visible: MailPeople.mode === "card"
                Layout.fillWidth: true
                known: root.known
            }
            ContactCardExisting {
                visible: MailPeople.mode === "existing"
                Layout.fillWidth: true
            }
        }
    }
}
