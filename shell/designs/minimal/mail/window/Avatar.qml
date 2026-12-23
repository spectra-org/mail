import QtQuick
import Quickshell.Widgets
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// A sender's round avatar: the contact's photo (M19, Contacts' thumbnail),
// else the name's initials on a colour of its own. While sharing: initials.
//   name, photo ("" none), size
Rectangle {
    id: root

    property string name: ""
    property string photo: ""
    property int size: MailLook.avatar
    readonly property bool pictured: !Mail.sharing && photo !== "" && img.status === Image.Ready

    width: size
    height: size
    radius: Look.radiusFull
    color: MailLook.avatarColor(name)

    Label {
        anchors.centerIn: parent
        visible: !root.pictured
        role: root.size > MailLook.avatar ? "headline" : root.size > MailLook.avatarSmall ? "bodyStrong" : "caption"
        color: Look.onColour(root.color)
        text: MailLook.initials(root.name)
    }
    ClippingRectangle {
        anchors.fill: parent
        radius: root.radius
        color: "transparent"
        visible: root.pictured

        Image {
            id: img
            anchors.fill: parent
            source: !Mail.sharing && root.photo !== "" ? (root.photo.startsWith("/") ? "file://" + root.photo : root.photo) : ""
            sourceSize.width: root.size * 2
            sourceSize.height: root.size * 2
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            cache: true
        }
    }
}
