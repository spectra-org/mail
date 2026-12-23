pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../blocks"
import "../.."

// The menu on a misspelled word: up to five suggestions (1–5 pick one),
// Add to dictionary, Ignore; Esc closes it.
//   word, suggestions; picked(text), learn(), ignore(), closed()
Surface {
    id: root

    property string word: ""
    property var suggestions: []
    signal picked(string text)
    signal learn
    signal ignore
    signal closed

    level: "high"
    floating: true
    radius: Look.radiusSmall
    width: 240
    height: list.height + 2 * Look.space.xs
    focus: visible

    Keys.onPressed: event => {
        const n = event.key - Qt.Key_1;
        if (n >= 0 && n < root.suggestions.length) {
            root.picked(root.suggestions[n]);
            event.accepted = true;
        } else if (event.key === Qt.Key_Escape) {
            root.closed();
            event.accepted = true;
        }
    }

    Column {
        id: list
        x: Look.space.xs
        y: Look.space.xs
        width: root.width - 2 * Look.space.xs

        Label {
            visible: root.suggestions.length === 0
            x: Look.space.md
            height: Look.control.sm
            verticalAlignment: Text.AlignVCenter
            role: "bodySmall"
            color: Theme.outline
            text: "No suggestions"
        }
        Repeater {
            model: root.suggestions
            ListRow {
                required property string modelData
                required property int index
                width: list.width
                height: Look.control.sm
                radius: Look.radiusSmall
                onClicked: root.picked(modelData)
                Label {
                    x: Look.space.md
                    anchors.verticalCenter: parent.verticalCenter
                    role: "bodyStrong"
                    text: parent.modelData
                }
                Label {
                    anchors.right: parent.right
                    anchors.rightMargin: Look.space.md
                    anchors.verticalCenter: parent.verticalCenter
                    role: "bodySmall"
                    color: Theme.outline
                    text: String(parent.index + 1)
                }
            }
        }
        Rectangle {
            width: list.width
            height: 1
            color: Theme.outlineVariant
        }
        Repeater {
            model: [["library_add", "Add to dictionary"], ["visibility_off", "Ignore"]]
            ListRow {
                required property var modelData
                required property int index
                width: list.width
                height: Look.control.sm
                radius: Look.radiusSmall
                onClicked: index === 0 ? root.learn() : root.ignore()
                Icon {
                    id: ic
                    x: Look.space.md
                    anchors.verticalCenter: parent.verticalCenter
                    name: parent.modelData[0]
                    color: Theme.onSurfaceVariant
                }
                Label {
                    anchors.left: ic.right
                    anchors.leftMargin: Look.space.sm
                    anchors.verticalCenter: parent.verticalCenter
                    text: parent.modelData[1]
                }
            }
        }
    }
}
