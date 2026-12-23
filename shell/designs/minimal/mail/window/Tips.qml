pragma Singleton

import QtQuick

// The one tooltip of the Mail window (MB1a: the keys live in tooltips):
// the hovered control and its words; TipLayer draws it.
QtObject {
    property Item item: null
    property string text: ""
    property string side: "below"

    function show(at: Item, words: string, where: string): void {
        item = at;
        text = words;
        side = where;
    }
    function hide(at: Item): void {
        if (item === at)
            item = null;
    }
}
