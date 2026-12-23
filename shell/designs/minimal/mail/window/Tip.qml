import QtQuick
import "../../../../modules/mail"

// A tooltip for its parent (a Button or IconButton: `hovered`), e.g.
// "Archive (e)": below it, or `side: "right"` (the rail).
//   text, side
Item {
    id: root

    property string text: ""
    property string side: "below"
    readonly property Item target: parent
    readonly property bool on: text !== "" && (target?.hovered ?? false) && !MailMove.dragging

    onOnChanged: on ? Tips.show(target, text, side) : Tips.hide(target)
    // A label that changes under the pointer (Star, Unstar).
    onTextChanged: if (on)
        Tips.show(target, text, side)
    Component.onDestruction: Tips.hide(target)
}
