import QtQuick
import "../../../../core"
import "../.."
import "../../blocks"
import ".."

// An account as a named chip (MW1): its colour tinted, its name.
//   account: the account's state entry (name, colour)
Rectangle {
    id: root

    property var account: null
    readonly property color tone: MailLook.accountColor(account?.colour ?? "")

    width: t.implicitWidth + 2 * Look.space.sm
    height: MailLook.chip
    radius: Look.radiusFull
    color: Qt.alpha(tone, 0.18)

    Label {
        id: t
        anchors.centerIn: parent
        role: "caption"
        font.weight: Look.type.label.weight
        color: root.tone
        text: root.account?.name ?? ""
    }
}
