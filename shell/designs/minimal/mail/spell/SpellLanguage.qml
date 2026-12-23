import QtQuick
import "../../blocks"

// The spellcheck languages of a text, a chip (all are checked at once; the
// config picks them): "en_US + de_DE", a missing dictionary marked.
//   languages, installed
Chip {
    id: root

    property var languages: []
    property var installed: []

    readonly property var missing: languages.filter(l => !installed.includes(l))

    visible: languages.length > 0
    kind: "surface"
    icon: "spellcheck"
    text: languages.join(" + ") + (missing.length > 0 ? " · no dictionary: " + missing.join(", ") : "")
    Accessible.role: Accessible.StaticText
    Accessible.name: "Spellcheck languages " + languages.join(", ")
}
