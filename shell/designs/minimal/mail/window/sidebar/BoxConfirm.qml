import QtQuick
import "../../../../../core"
import "../../../../../modules/mail"
import "../../.."
import "../../../blocks"

// A delete asks under its row (M24 FM1a), saying what the provider does:
// Proton keeps a folder's mail (in All Mail) and drops its subfolders, a
// label's mail keeps its folders; plain IMAP deletes the mail with it.
//   box (the mailbox), indent
Rectangle {
    id: root

    property var box: null
    property int indent: 0
    readonly property bool proton: Mail.account(box?.account ?? "")?.kind === "proton"
    readonly property string name: MailBoxes.leaf(box)
    readonly property int mails: box?.total ?? 0
    readonly property string what: mails === 1 ? "1 mail" : mails + " mails"

    height: col.height + 2 * Look.space.md
    radius: Look.radiusSmall
    color: Theme.surface
    border.width: 1
    border.color: Theme.outlineVariant

    Column {
        id: col
        x: Look.space.md + root.indent
        y: Look.space.md
        width: root.width - x - Look.space.md
        spacing: Look.space.sm

        Label {
            width: parent.width
            wrapMode: Text.Wrap
            role: "bodySmall"
            color: Theme.onSurfaceVariant
            text: root.box?.kind === "tag" ? "Delete the label “" + root.name + "”? The " + root.what + " keep their folders; only the label goes" + (root.proton ? ", also in Proton." : ".") : root.proton ? "Delete the folder “" + root.name + "”? Its subfolders go too; its " + root.what + " stay in Proton’s All Mail." : "Delete “" + root.name + "” and its " + root.what + " on the server?"
        }
        Row {
            spacing: Look.space.sm
            Button {
                size: "sm"
                kind: "tonal"
                text: "Cancel"
                onClicked: MailBoxes.cancel()
            }
            Button {
                size: "sm"
                fill: Theme.error
                contentColor: Theme.onError
                text: "Delete"
                onClicked: MailBoxes.remove(root.box.id)
            }
        }
    }
}
