pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../blocks"
import "../../accounts"
import "../.."
import ".."

// Proton's later sign-in steps (M12), as Bridge asks for them: the
// one-time code from the authenticator (typed, pasted or typed in by the
// vault: the field is named "One-time code" for its autofill), or the
// mailbox password of a two-password account. Enter goes on.
//   stage: "code" | "second_password"; problem, showAll: the form's
//   (read) code, second; focusField(); accepted()
Column {
    id: root

    property string stage: ""
    property string problem: ""
    property bool showAll: false
    readonly property string code: codeField.text.replace(/\s/g, "")
    readonly property string second: secondField.text

    signal accepted

    function focusField(): void {
        (stage === "code" ? codeField : secondField).forceActiveFocus();
    }
    function clear(): void {
        codeField.text = "";
        secondField.text = "";
    }

    spacing: Look.space.md

    Label {
        width: parent.width
        role: "body"
        wrapMode: Text.Wrap
        color: Theme.onSurfaceVariant
        text: root.stage === "code" ? "Proton asks for the code from your authenticator app." : "This account has a second password for its mailbox."
    }
    AccountFormField {
        visible: root.stage === "code"
        width: Math.min(parent.width, 280)
        label: "Two-factor code"
        field: codeField
        problem: root.stage === "code" ? root.problem : ""
        showAll: root.showAll
        Field {
            id: codeField
            width: parent.width
            fill: Theme.surfaceContainerHighest
            placeholder: "123456"
            onAccepted: root.accepted()
        }
    }
    Binding {
        target: codeField.input
        property: "Accessible.name"
        value: "One-time code"
    }
    AccountFormField {
        visible: root.stage === "second_password"
        width: parent.width / 2
        label: "Mailbox password"
        hint: "Goes to Proton through Bridge; Mail never keeps it."
        field: secondField
        problem: root.stage === "second_password" ? root.problem : ""
        showAll: root.showAll
        Field {
            id: secondField
            width: parent.width
            fill: Theme.surfaceContainerHighest
            password: true
            onAccepted: root.accepted()
        }
    }
    Binding {
        target: secondField.input
        property: "Accessible.name"
        value: "Mailbox password"
    }
}
