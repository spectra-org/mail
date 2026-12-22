pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// The from picker (MC2): every identity of every account, the account's
// chip beside each; picking one also picks the account it sends through.
//   identity ({account, address}); picked(identity)
Column {
    id: root

    property var identity: null
    property bool open: false
    signal picked(var identity)

    spacing: 2

    ListRow {
        width: root.width
        height: Look.control.md
        radius: Look.radiusSmall
        tabStop: true
        Accessible.name: "From " + (root.identity?.address ?? "")
        onClicked: root.open = !root.open

        Label {
            x: Look.space.md
            anchors.verticalCenter: parent.verticalCenter
            role: "bodySmall"
            color: Theme.outline
            text: "From"
        }
        Label {
            x: Look.space.md + 56
            anchors.verticalCenter: parent.verticalCenter
            text: root.identity?.address ?? "No account yet"
        }
        AccountChip {
            anchors.right: arrow.left
            anchors.rightMargin: Look.space.sm
            anchors.verticalCenter: parent.verticalCenter
            account: Mail.account(root.identity?.account ?? "")
        }
        Icon {
            id: arrow
            anchors.right: parent.right
            anchors.rightMargin: Look.space.md
            anchors.verticalCenter: parent.verticalCenter
            name: root.open ? "expand_less" : "expand_more"
            color: Theme.outline
        }
    }
    Repeater {
        model: root.open ? Mail.identities() : []
        ListRow {
            required property var modelData
            width: root.width
            height: Look.control.md
            radius: Look.radiusSmall
            selected: root.identity?.address === modelData.address
            onClicked: {
                root.open = false;
                root.picked(modelData);
            }
            Label {
                x: Look.space.md + 56
                anchors.verticalCenter: parent.verticalCenter
                text: parent.modelData.address
            }
            AccountChip {
                anchors.right: parent.right
                anchors.rightMargin: Look.space.md + Look.icon.md + Look.space.sm
                anchors.verticalCenter: parent.verticalCenter
                account: Mail.account(parent.modelData.account)
            }
        }
    }
}
