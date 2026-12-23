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
        keys: ["e"],
        text: "Archive"
    },
    {
        group: "mail",
        keys: ["#"],
        text: "Delete"
    },
    {
        group: "mail",
        keys: ["!"],
        text: "Spam"
    },
    {
        group: "mail",
        keys: ["s"],
        text: "Star"
    },
    {
        group: "mail",
        keys: ["l"],
        text: "Labels"
    },
    {
        group: "mail",
        keys: ["u"],
        text: "Mark unread"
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

// The cheat sheet: [{title, rows: [{keys: [caps(k)], text}]}].
function sheet() {
    return Km.sheet(groups, keymap);
}
