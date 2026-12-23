pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// Labels as small chips in their colour (M15 LB1a): at most `max`, then
// "+n"; with `removable` each has an × that takes it off.
//   labels (label ids); max (0: all); removable
Row {
    id: root

    property var labels: []
    property int max: 0
    property bool removable: false
    readonly property var shown: max > 0 ? labels.slice(0, max) : labels

    spacing: Look.space.xs

    Repeater {
        model: root.shown
        Rectangle {
            id: chip
            required property string modelData
            readonly property string name: MailLabels.name(modelData)
            readonly property color tone: MailLook.folderColor(name)
            width: inner.implicitWidth + 2 * Look.space.sm
            height: MailLook.chip
            radius: Look.radiusFull
            color: Qt.alpha(tone, 0.18)
            Accessible.name: "Label " + name

            Row {
                id: inner
                anchors.centerIn: parent
                spacing: Look.space.xs
                Rectangle {
                    anchors.verticalCenter: parent.verticalCenter
                    width: MailLook.dot - 2
                    height: width
                    radius: Look.radiusFull
                    color: chip.tone
                }
                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    role: "caption"
                    font.weight: Look.type.label.weight
                    color: Theme.onSurface
                    text: chip.name
                }
                Icon {
                    visible: root.removable
                    anchors.verticalCenter: parent.verticalCenter
                    name: "close"
                    size: Look.icon.sm
                    color: Theme.outline
                    MouseArea {
                        anchors.fill: parent
                        anchors.margins: -Look.space.xs
                        cursorShape: Qt.PointingHandCursor
                        onClicked: MailLabels.set(chip.modelData, false)
                    }
                }
            }
        }
    }
    Label {
        visible: root.labels.length > root.shown.length
        anchors.verticalCenter: parent.verticalCenter
        role: "caption"
        color: Theme.outline
        text: "+" + (root.labels.length - root.shown.length)
    }
}
