pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"

// A wavy line in the error colour under each range of a TextEdit's text.
//   editor: the TextEdit (this item lies over it)
//   ranges: [[start, end], …] in the editor's positions
Item {
    id: root

    property var editor: null
    property var ranges: []

    Repeater {
        // A check answered for a longer text than the editor holds now: none.
        model: root.editor ? root.ranges.filter(r => r[1] <= root.editor.length) : []
        Canvas {
            id: wave
            required property var modelData
            // Read again when the text reflows.
            readonly property rect a: {
                root.editor.width;
                root.editor.contentHeight;
                return root.editor.positionToRectangle(modelData[0]);
            }
            readonly property rect b: {
                root.editor.width;
                root.editor.contentHeight;
                return root.editor.positionToRectangle(modelData[1]);
            }
            // A word wrapped over two lines: marked to its first line's end.
            x: a.x
            y: a.y + a.height - height - 1
            width: Math.max(4, (b.y === a.y ? b.x : root.editor.width) - a.x)
            height: 4
            onWidthChanged: requestPaint()
            onPaint: {
                const c = getContext("2d");
                c.reset();
                c.strokeStyle = Theme.error;
                c.lineWidth = 1.2;
                c.beginPath();
                c.moveTo(0, 3);
                for (let x = 0; x <= width; x += 2)
                    c.lineTo(x, (x / 2) % 2 === 0 ? 3 : 1);
                c.stroke();
            }
        }
    }
}
