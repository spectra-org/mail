import QtQuick
import "../../../../../core"
import "../../.."
import "../../../blocks"

// A group's title in the sidebar (Folders, Labels, Views, Accounts).
Label {
    leftPadding: Look.space.sm
    topPadding: Look.space.md
    bottomPadding: Look.space.xs
    role: "caption"
    font.weight: Look.type.label.weight
    color: Theme.outline
}
