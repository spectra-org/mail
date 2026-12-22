import QtQuick
import "../../../../core"
import "../.."
import "../../blocks"
import ".."

// A sender's round avatar: the name's initials on a colour of its own.
//   name, size
Rectangle {
    id: root

    property string name: ""
    property int size: MailLook.avatar

    width: size
    height: size
    radius: Look.radiusFull
    color: MailLook.avatarColor(name)

    Label {
        anchors.centerIn: parent
        role: root.size > MailLook.avatarSmall ? "bodyStrong" : "caption"
        color: Look.onColour(root.color)
        text: MailLook.initials(root.name)
    }
}
