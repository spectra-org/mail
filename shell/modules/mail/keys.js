.pragma library
.import "../windows/keymap.js" as Km

// The Mail window's keys for the cheat sheet (`?`, MB1a). Entries
// without `act` (keymap.js): MailView's key() handles
// them, so a key added there is added here too.

const groups = [
    {
        id: "move",
        title: "Moving"
    },
    {
        id: "mail",
        title: "Mail"
    },
    {
        id: "write",
        title: "Writing"
    },
    {
        id: "window",
        title: "Window"
    }
];

const keymap = [
    {
        group: "move",
        keys: ["j", "down"],
        text: "Next conversation"
    },
    {
        group: "move",
        keys: ["k", "up"],
        text: "Previous conversation"
    },
    {
        group: "move",
        keys: ["o", "enter"],
        text: "Open"
    },
    {
        group: "move",
        keys: ["escape"],
        text: "Back, clear the selection"
    },
    {
        group: "move",
        keys: ["/"],
        text: "Search all accounts"
    },
    {
        group: "mail",
        action: "archive",
        keys: ["e"],
        text: "Archive"
    },
    {
        group: "mail",
        action: "trash",
        keys: ["#"],
        text: "Move to trash"
    },
    {
        group: "mail",
        action: "spam",
        keys: ["!"],
        text: "Spam"
    },
    {
        group: "mail",
        action: "star",
        keys: ["s"],
        text: "Star or unstar"
    },
    {
        group: "mail",
        keys: ["l"],
        text: "Labels"
    },
    {
        group: "mail",
        action: "unread",
        keys: ["u"],
        text: "Mark read or unread"
    },
    {
        group: "mail",
        keys: ["z"],
        text: "Undo the move"
    },
    {
        group: "mail",
        keys: ["shift+o"],
        text: "Original look"
    },
    {
        group: "write",
        keys: ["r"],
        text: "Reply"
    },
    {
        group: "write",
        keys: ["a"],
        text: "Reply all"
    },
    {
        group: "write",
        keys: ["f"],
        text: "Forward"
    },
    {
        group: "write",
        keys: ["c"],
        text: "New mail"
    },
    {
        group: "window",
        keys: ["b"],
        text: "Fold the sidebar"
    },
    {
        group: "window",
        keys: ["g"],
        text: "Sync now"
    },
    {
        group: "window",
        keys: ["?"],
        text: "These keys"
    }
];

// The actions [keys] may rebind (`archive = "e"`, one character each):
// the key that runs one, the config's or the entry's.
function key(action, cfg) {
    const k = cfg ? cfg[action] : undefined;
    if (typeof k === "string" && k.length === 1)
        return k;
    const e = keymap.find(x => x.action === action);
    return e ? e.keys[0] : "";
}

// A tooltip with its key: "Archive (e)".
function tip(text, action, cfg) {
    return text + " (" + key(action, cfg) + ")";
}

// The cheat sheet: [{title, rows: [{keys: [caps(k)], text}]}], with
// [keys]' rebinds.
function sheet(cfg) {
    return Km.sheet(groups, keymap.map(e => e.action ? Object.assign({}, e, {
            keys: [key(e.action, cfg)]
        }) : e));
}
