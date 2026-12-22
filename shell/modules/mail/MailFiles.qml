pragma Singleton

import Quickshell
import QtQuick
import "../../core"

// Attachments: fetched by the service into its cache on demand, opened
// (pictures in the window's preview, other files with the desktop's app
// through xdg-open), saved where a file dialog says. Data only.
Singleton {
    id: root

    // The picture shown big: {path, name, id, index}; null: none.
    property var preview: null

    function isImage(a: var): bool {
        return (a?.mime ?? "").startsWith("image/");
    }

    function pathOf(url: var): string {
        const s = url.toString();
        return s.startsWith("file://") ? decodeURIComponent(s.slice(7)) : s;
    }

    // `done(path)` once the file is in the cache ("" on an error).
    function fetch(id: string, index: int, done: var): void {
        MailLink.request({
            type: "attachment",
            id: id,
            index: index
        }, m => {
            if (m.type === "file")
                done(m.path);
            else {
                Mail.error = m.error ?? "";
                done("");
            }
        });
    }

    function open(id: string, index: int, a: var): void {
        fetch(id, index, path => {
            if (path === "")
                return;
            if (root.isImage(a))
                root.preview = {
                    path: path,
                    name: a.name,
                    id: id,
                    index: index
                };
            else
                AppScope.openUrl("file://" + encodeURI(path));
        });
    }

    // One (`index`) or all (-1) to `url`: a file for one, a folder for all.
    function save(id: string, index: int, url: var): void {
        const o = {
            type: "attachment",
            id: id,
            save: pathOf(url)
        };
        if (index >= 0)
            o.index = index;
        MailLink.request(o, m => {
            if (m.type === "file")
                MailMove.say("Saved to " + m.path);
            else
                Mail.error = m.error ?? "";
        });
    }
}
