import QtQuick
import "../../../../../modules/mail"

// Views as sidebar entries: the unified ones (2+ accounts) and your own.
//   views, width
Column {
    id: root

    property var views: []

    spacing: 2

    Repeater {
        model: root.views
        SideItem {
            required property var modelData
            width: root.width
            icon: modelData.icon
            text: modelData.id === "unified:inbox" ? "All inboxes" : modelData.name
            count: modelData.unread
            accent: modelData.id === "unified:inbox" || modelData.id === "unread"
            selected: Mail.view === modelData.id
            onClicked: Mail.show(modelData.id)
        }
    }
}
