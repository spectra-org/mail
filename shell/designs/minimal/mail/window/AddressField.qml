pragma ComponentBehavior: Bound

import Quickshell
import QtQuick
import "../../../../core"
import "../../../../modules/mail"
import "../.."
import "../../blocks"
import ".."
import "recipients"
import "recipients/addresses.js" as Addr

// An address field (M22 RC1): the recipients as chips (who each one is
// comes from MailPeople's lookup, asked when the chips change, never per
// key), the typed one after them with completion (MailDrafts.complete:
// groups first; Down/Up pick, Enter, Tab or a click takes it). A comma,
// semicolon, Enter, Tab or leaving the field makes a chip; a pasted list
// makes one each. Backspace on an empty caret selects the last chip,
// again (or Delete) removes it; Left/Right move the selection, Enter opens
// its card, Esc types again. The text stays "Name <addr>, …" (M18). A
// group becomes a chip above the field (CG3, GroupChip), to Bcc unless
// `[compose] group_bcc = false`.
//   text; placeholder; icon; field ("to", "cc", "bcc"); place (the card's
//   window, MailPeople); addresses, invalid (read); groups; edited()
Column {
    id: root

    property string text: ""
    property string placeholder: ""
    property string icon: "person"
    property string field: "to"
    property string place: "view"
    property var groups: []
    property var found: []
    property int pick: 0
    property var chips: []
    property int selected: -1
    property bool _own: false
    property bool _setting: false
    readonly property var addresses: Addr.all(text)
    // Chips only: the text being typed never counts (Send must not flicker).
    readonly property var invalid: chips.filter(a => !Addr.parse(a).valid)
    readonly property string typing: box.input.text.trim()
    readonly property bool focused: box.focused
    signal edited

    function label(c: var): string {
        if (c.kind === "group")
            return c.name + " · " + c.with_email + " of " + c.members + " with email";
        return Addr.mailbox(c.name, c.address);
    }

    // The text from the chips and what is typed after them.
    function write(): void {
        const t = Addr.join(chips) + (chips.length > 0 ? ", " : "") + box.input.text;
        if (t === text)
            return;
        _own = true;
        text = t;
        _own = false;
        edited();
    }
    function setInput(t: string): void {
        _setting = true;
        box.input.text = t;
        box.input.cursorPosition = t.length;
        _setting = false;
    }
    // Text set from outside (a draft opened): all chips.
    function adopt(): void {
        chips = Addr.all(text);
        setInput("");
    }
    function commit(): void {
        const t = box.input.text.trim();
        if (t === "")
            return;
        chips = chips.concat(Addr.pasted(t));
        setInput("");
        write();
    }
    function remove(i: int): void {
        chips = chips.filter((_, j) => j !== i);
        selected = -1;
        write();
    }
    function edit(i: int): void {
        commit();
        const raw = chips[i];
        chips = chips.filter((_, j) => j !== i);
        selected = -1;
        setInput(raw);
        box.input.forceActiveFocus();
        write();
    }
    function paste(t: string): void {
        const list = Addr.pasted(t);
        if (list.length <= 1 && !Addr.split(t).pieces.length) {
            box.input.insert(box.input.cursorPosition, t.trim());
            return;
        }
        commit();
        chips = chips.concat(list);
        write();
    }
    function card(i: int): void {
        const e = Addr.parse(chips[i]);
        if (e.valid)
            MailPeople.showIn(place, e.address, e.name, box.chipAt(i));
    }

    // A group of Contacts by id, as it is now.
    function addGroup(id: string): void {
        MailDrafts.expand(id, e => {
            if (!e || root.groups.some(g => g.id === e.group))
                return;
            root.groups = root.groups.concat([
                {
                    id: e.group,
                    name: e.name,
                    field: root.field,
                    bcc: Mail.state?.compose?.group_bcc ?? true,
                    members: e.addresses,
                    dropped: [],
                    skipped: e.skipped,
                    open: false
                }
            ]);
            root.edited();
        });
    }

    function take(i: int): void {
        const c = found[i];
        found = [];
        setInput("");
        if (c.kind === "group") {
            write();
            addGroup(c.id);
            return;
        }
        chips = chips.concat([label(c)]);
        write();
    }

    function forceActiveFocus(): void {
        box.input.forceActiveFocus();
    }
    function chipAt(i: int): Item {
        return box.chipAt(i);
    }

    function key(event: var): void {
        const k = event.key, ctrl = event.modifiers & Qt.ControlModifier;
        const enter = k === Qt.Key_Return || k === Qt.Key_Enter;
        if (found.length > 0) {
            if (k === Qt.Key_Down)
                pick = (pick + 1) % found.length;
            else if (k === Qt.Key_Up)
                pick = (pick + found.length - 1) % found.length;
            else if ((enter && !ctrl) || k === Qt.Key_Tab)
                take(pick);
            else if (k === Qt.Key_Escape)
                found = [];
            else
                return;
            event.accepted = true;
            return;
        }
        if (selected >= 0) {
            const last = chips.length - 1;
            if (k === Qt.Key_Backspace || k === Qt.Key_Delete)
                remove(selected);
            else if (k === Qt.Key_Left)
                selected = Math.max(0, selected - 1);
            else if (k === Qt.Key_Right)
                selected = selected >= last ? -1 : selected + 1;
            else if (enter && !ctrl)
                card(selected);
            else if (k === Qt.Key_Escape)
                selected = -1;
            else {
                selected = -1;
                return;
            }
            event.accepted = true;
            return;
        }
        const atStart = box.input.cursorPosition === 0 && box.input.selectedText === "";
        if ((k === Qt.Key_Backspace || k === Qt.Key_Left) && atStart && chips.length > 0) {
            selected = chips.length - 1;
            event.accepted = true;
        } else if (k === Qt.Key_V && ctrl) {
            paste(Quickshell.clipboardText);
            event.accepted = true;
        } else if (enter && typing !== "") {
            commit();
            event.accepted = !ctrl;
        } else if (k === Qt.Key_Tab || k === Qt.Key_Backtab) {
            commit();
        }
    }

    onTextChanged: if (!_own)
        adopt()
    onChipsChanged: MailPeople.whom(chips)
    Component.onCompleted: adopt()

    spacing: Look.space.xs

    Connections {
        target: MailPeople
        function onCleared() {
            MailPeople.whom(root.chips);
        }
    }

    Timer {
        id: ask
        interval: 150
        onTriggered: {
            const t = root.typing;
            if (t.length < 2 || !box.focused) {
                root.found = [];
                return;
            }
            MailDrafts.complete(t, list => {
                root.found = list.filter(x => x.kind === "group" ? !root.groups.some(g => g.id === x.id) : !root.addresses.some(a => a.indexOf(x.address) >= 0));
                root.pick = 0;
            });
        }
    }

    Repeater {
        model: root.groups
        GroupChip {
            required property var modelData
            required property int index
            width: root.width
            group: modelData
            onEdited: g => {
                const all = root.groups.slice();
                all[index] = g;
                root.groups = all;
                root.edited();
            }
            onRemoved: {
                root.groups = root.groups.filter((_, j) => j !== index);
                root.edited();
            }
        }
    }

    RecipientBox {
        id: box
        width: root.width
        icon: root.icon
        placeholder: root.placeholder
        chips: root.chips
        selected: root.selected
        onPicked: i => {
            root.selected = i;
            box.input.forceActiveFocus();
        }
        onRemoved: i => root.remove(i)
        onEdit: i => root.edit(i)
        onKeyPressed: event => root.key(event)
        onFocusedChanged: if (!focused) {
            root.found = [];
            root.selected = -1;
            root.commit();
        }
        Connections {
            target: box.input
            function onTextChanged() {
                if (root._setting)
                    return;
                root.selected = -1;
                const s = Addr.split(box.input.text);
                if (s.pieces.length > 0) {
                    root.chips = root.chips.concat(s.pieces);
                    root.setInput(s.tail);
                }
                root.write();
                ask.restart();
            }
        }
    }

    Completions {
        width: root.width
        found: root.found
        pick: root.pick
        onTaken: i => root.take(i)
    }
}
