pragma ComponentBehavior: Bound

import QtQuick

// Spellcheck for one TextEdit: put it inside the editor. It asks the
// checker a short while after the last key, marks the misspelled words
// (marks after the edit move with the text meanwhile), and opens the menu
// on a right-click or `openAt(position)` (Ctrl+. at the cursor). Ignored
// words last as long as this item. Knows no app: the checker comes as
// functions.
//   editor; language ("" : off)
//   check(language, text, done([[start, end], …]))
//   suggest(language, word, done([words])); learn(word)
Item {
    id: root

    property var editor: parent
    property string language: ""
    property var check: null
    property var suggest: null
    property var learn: null
    property int quiet: 400

    property var ranges: []
    property var ignored: []
    readonly property var shown: ranges.filter(r => !ignored.includes(editor.text.slice(r[0], r[1])))
    readonly property bool on: language !== "" && check !== null
    property int _length: 0
    property var _range: null

    anchors.fill: parent

    function run(): void {
        if (!on) {
            ranges = [];
            return;
        }
        const text = editor.text;
        const lang = language;
        check(lang, text, r => {
            if (editor.text === text && language === lang)
                ranges = r ?? [];
        });
    }

    // Marks after the edit move with it; the one at the cursor goes until
    // the next check.
    function shift(): void {
        const d = editor.length - _length;
        _length = editor.length;
        const at = editor.cursorPosition - Math.max(d, 0);
        ranges = ranges.filter(r => r[1] < at || r[0] > at).map(r => r[0] > at ? [r[0] + d, r[1] + d] : r);
    }

    function rangeAt(pos: int): var {
        return shown.find(r => r[0] <= pos && pos <= r[1]) ?? null;
    }

    function openAt(pos: int): bool {
        const r = rangeAt(pos);
        if (!r || !suggest)
            return false;
        const word = editor.text.slice(r[0], r[1]);
        _range = r;
        const end = editor.positionToRectangle(r[0]);
        menu.word = word;
        menu.suggestions = [];
        menu.x = Math.min(end.x, width - menu.width);
        menu.y = end.y + end.height + menu.height + 4 > height && end.y > menu.height ? end.y - menu.height - 4 : end.y + end.height + 4;
        menu.visible = true;
        menu.forceActiveFocus();
        suggest(language, word, s => {
            if (menu.word === word)
                menu.suggestions = s ?? [];
        });
        return true;
    }

    function close(): void {
        menu.visible = false;
        editor.forceActiveFocus();
    }

    onLanguageChanged: {
        ranges = [];
        run();
    }
    Component.onCompleted: {
        _length = editor.length;
        Qt.callLater(run);
    }

    Connections {
        target: root.editor
        function onTextChanged(): void {
            root.shift();
            wait.restart();
        }
    }

    Timer {
        id: wait
        interval: root.quiet
        onTriggered: root.run()
    }

    SpellMarks {
        anchors.fill: parent
        editor: root.editor
        ranges: root.shown
    }

    // Only the right button: a left press still reaches the text.
    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.RightButton
        cursorShape: Qt.IBeamCursor
        onClicked: mouse => {
            const pos = root.editor.positionAt(mouse.x, mouse.y);
            if (root.openAt(pos))
                root.editor.cursorPosition = pos;
        }
    }

    SpellMenu {
        id: menu
        visible: false
        z: 1
        onPicked: text => {
            const r = root._range;
            root.close();
            root.editor.remove(r[0], r[1]);
            root.editor.insert(r[0], text);
            root.editor.cursorPosition = r[0] + text.length;
        }
        onLearn: {
            const w = word;
            root.close();
            root.ignored = root.ignored.concat([w]);
            root.learn?.(w);
        }
        onIgnore: {
            root.ignored = root.ignored.concat([word]);
            root.close();
        }
        onClosed: root.close()
    }
}
