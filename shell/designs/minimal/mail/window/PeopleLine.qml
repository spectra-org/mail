import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."

// A message's "to …" line (M19): every recipient by its contact's name
// (else the header's), each a press away from its contact card. One line,
// cut at the end.
//   message
Item {
    id: root

    property var message: ({})
    readonly property var people: (message.to ?? []).concat(message.cc ?? []).map(m => {
        const lt = m.lastIndexOf("<");
        const addr = (lt >= 0 && m.endsWith(">") ? m.slice(lt + 1, -1) : m).trim().toLowerCase();
        const name = lt > 0 ? m.slice(0, lt).trim().replace(/^"|"$/g, "") : "";
        return {
            address: addr,
            header: name,
            shown: MailPeople.shown((root.message.contacts ?? {})[addr], name, addr)
        };
    })

    implicitHeight: line.implicitHeight
    clip: true

    Row {
        id: line
        Label {
            role: "bodySmall"
            color: Theme.outline
            text: "to "
        }
        Repeater {
            model: root.people
            Label {
                id: who
                required property var modelData
                required property int index
                role: "bodySmall"
                color: Theme.outline
                text: modelData.shown + (index < root.people.length - 1 ? ", " : "")
                font.underline: hover.hovered
                HoverHandler {
                    id: hover
                    cursorShape: Qt.PointingHandCursor
                }
                TapHandler {
                    onTapped: MailPeople.show(who.modelData.address, who.modelData.header, who)
                }
            }
        }
    }
}
