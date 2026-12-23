import QtQuick
import "../../blocks"

// The spellcheck language of a text, a chip: a press takes the next one.
//   language, languages, installed; picked(language)
Chip {
    id: root

    property string language: ""
    property var languages: []
    property var installed: []
    signal picked(string language)

    readonly property bool missing: language !== "" && !installed.includes(language)

    visible: languages.length > 0
    kind: "surface"
    icon: "spellcheck"
    text: language + (missing ? " · no dictionary" : "")
    Accessible.role: Accessible.Button
    Accessible.name: "Spellcheck language " + language

    MouseArea {
        anchors.fill: parent
        enabled: root.languages.length > 1
        cursorShape: Qt.PointingHandCursor
        onClicked: {
            const i = root.languages.indexOf(root.language);
            root.picked(root.languages[(i + 1) % root.languages.length]);
        }
    }
}
