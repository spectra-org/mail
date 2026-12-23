import QtQuick
import "../../../../../core"
import "../../../../../modules/mail"
import "../../.."
import "../../../blocks"
import "../.."
import ".."

// The compose window's To, Cc and Bcc (M22 RC1 chips), filled from the
// draft it starts from; Cc and Bcc behind "Cc Bcc" until one is used.
// Shown while sharing too: the chips are grey then.
//   start (the draft), copies; to, cc, bcc (read); invalid (read: every
//   field's); touched()
Column {
    id: root

    property var start: ({})
    property bool copies: (start.cc ?? []).length > 0 || (start.bcc ?? []).length > 0
    readonly property alias to: to
    readonly property alias cc: cc
    readonly property alias bcc: bcc
    readonly property var invalid: to.invalid.concat(cc.invalid, bcc.invalid)
    signal touched

    // Typed text becomes chips (Send does this before it checks them).
    function commit(): void {
        to.commit();
        cc.commit();
        bcc.commit();
    }

    spacing: Look.space.sm

    Row {
        width: parent.width
        spacing: Look.space.sm
        AddressField {
            id: to
            field: "to"
            place: "compose"
            width: parent.width - (root.copies ? 0 : more.width + Look.space.sm)
            icon: "person"
            placeholder: "To"
            text: (root.start.to ?? []).join(", ")
            onEdited: root.touched()
            Component.onCompleted: {
                forceActiveFocus();
                if (root.start.group)
                    addGroup(root.start.group);
            }
        }
        Button {
            id: more
            visible: !root.copies
            kind: "plain"
            text: "Cc Bcc"
            onClicked: root.copies = true
        }
    }
    AddressField {
        id: cc
        field: "cc"
        place: "compose"
        visible: root.copies
        width: parent.width
        icon: "group"
        placeholder: "Cc"
        text: (root.start.cc ?? []).join(", ")
        onEdited: root.touched()
    }
    AddressField {
        id: bcc
        field: "bcc"
        place: "compose"
        visible: root.copies
        width: parent.width
        icon: "visibility_off"
        placeholder: "Bcc"
        text: (root.start.bcc ?? []).join(", ")
        onEdited: root.touched()
    }
}
