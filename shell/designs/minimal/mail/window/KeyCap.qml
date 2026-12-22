import QtQuick
import "../../../../core"
import "../.."

// A key in the status line's hints.
Rectangle {
    property alias text: t.text

    height: Look.icon.sm + Look.stroke.ring
    width: Math.max(height, t.implicitWidth + Look.space.sm + Look.space.xs)
    radius: Look.radiusSmall / 2
    color: Theme.surfaceContainerHigh

    Text {
        id: t
        anchors.centerIn: parent
        font.family: Look.fontFamily
        font.pixelSize: Look.type.caption.size
        font.weight: Look.type.label.weight
        color: Theme.onSurfaceVariant
    }
}
