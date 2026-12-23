pragma Singleton

import Quickshell
import QtQuick
import "../../../core"
import "../../../modules/mail"
import ".."

// The Mail window's sizes (MW1, MA1, MR1, MC1/MC2; decision M8), the
// avatars' and accounts' colours, on Look's scale and Theme's roles only.
Singleton {
    readonly property size floatSize: Qt.size(1280, 800)
    readonly property real floatShare: 0.85
    readonly property size windowMin: Qt.size(640, 440)
    readonly property int sidebar: 248
    readonly property int rail: 64
    readonly property int list: 400
    readonly property int listRail: 440
    // Below this only one pane: the list, then the conversation (Esc back).
    readonly property int narrow: 820
    readonly property int row: 76
    readonly property int avatar: Look.control.sm
    readonly property int avatarSmall: 28
    // The contact card (M19 CC1): its width and its photo.
    readonly property int card: 320
    readonly property int cardAvatar: 56
    readonly property int chip: 20
    readonly property int dot: Look.space.sm
    readonly property int pad: Look.space.lg
    readonly property size composeSize: Qt.size(720, 640)
    readonly property int accountList: 240
    readonly property int accountKey: 96
    readonly property int accountsNarrow: 600
    readonly property var avatarColors: [Theme.primary, Theme.green, Theme.yellow, Theme.sky, Theme.red, Theme.teal, Theme.mauve, Theme.peach]

    // An account's colour: its theme role name (`mauve`), else primary.
    function accountColor(name: string): color {
        const c = Theme[name];
        return c !== undefined ? c : Theme.primary;
    }

    function roleIcon(role: string, kind: string): string {
        const icons = {
            inbox: "inbox",
            sent: "send",
            drafts: "draft",
            trash: "delete",
            spam: "report",
            archive: "archive",
            starred: "star",
            all: "all_inbox"
        };
        return icons[role] ?? (kind === "tag" ? "label" : "folder");
    }

    // A folder or label: the config's colour for its name ([labels] colours,
    // M24), else one of its own (the provider gives none).
    function folderColor(name: string): color {
        const own = Theme[MailLink.state.labels?.colours?.[name] ?? ""];
        return own !== undefined ? own : avatarColor(name);
    }

    function avatarColor(name: string): color {
        let s = 0;
        for (let i = 0; i < name.length; i++)
            s += name.charCodeAt(i);
        return avatarColors[s % avatarColors.length];
    }

    function initials(name: string): string {
        return name.split(/[\s.@_-]+/).filter(w => w.length > 0).slice(0, 2).map(w => w[0].toUpperCase()).join("");
    }

    // Today: the time; this week: the day; else the date.
    function when(secs: int, now: var): string {
        const d = new Date(secs * 1000);
        const n = now ?? new Date();
        if (d.toDateString() === n.toDateString())
            return Qt.formatTime(d, "hh:mm");
        if (n - d < 6 * 86400000)
            return Qt.formatDate(d, "ddd");
        return Qt.formatDate(d, d.getFullYear() === n.getFullYear() ? "d MMM" : "d MMM yyyy");
    }

    function day(secs: int, now: var): string {
        const d = new Date(secs * 1000);
        const n = now ?? new Date();
        if (d.toDateString() === n.toDateString())
            return "Today";
        const y = new Date(n.getTime() - 86400000);
        if (d.toDateString() === y.toDateString())
            return "Yesterday";
        return "Earlier";
    }
}
