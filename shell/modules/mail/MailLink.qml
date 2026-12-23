pragma Singleton

import Quickshell
import QtQuick
import "../../core"

// The window's connection to `spectra-mail` (ServiceLink, role `app`;
// docs/protocol.md). Starts the service when none answers. Data only;
// nothing of a mail is ever logged.
//   state: the last `state`; connected
//   request(obj, done): sends obj with a new seq; done(msg) gets its answer
//   message(msg): every message without a waiting request
Singleton {
    id: root

    readonly property bool connected: link.connected && link.versionOk
    // false: no service (the gallery fills Mail itself).
    property bool live: true
    property var state: ({
            accounts: [],
            unread: 0,
            sharing: false,
            prefs: ({}),
            views: []
        })
    property int seq: 0
    property var waiting: ({})

    signal message(var msg)
    signal ready
    // Every request, before it goes (the probes read them).
    signal requested(var obj)

    function send(obj: var): void {
        if (connected)
            link.send(obj);
    }

    function request(obj: var, done: var): void {
        requested(obj);
        if (!connected) {
            done?.({
                type: "done",
                error: "the mail service isn't running"
            });
            return;
        }
        seq += 1;
        obj.seq = seq;
        if (done)
            waiting[seq] = done;
        link.send(obj);
    }

    ServiceLink {
        id: link
        app: "mail"
        binEnv: "SPECTRA_MAIL"
        client: "window"
        onHello: ok => {
            if (ok) {
                link.send({
                    type: "hello",
                    client: "window",
                    role: "app"
                });
                root.ready();
            }
        }
        onLost: {
            if (root.live)
                root.state = {
                    accounts: [],
                    unread: 0,
                    sharing: false,
                    prefs: ({}),
                    views: []
                };
        }
        onRetried: {
            if (root.live)
                link.start();
        }
        onMessage: msg => {
            if (!root.live)
                return;
            if (msg.type === "state") {
                root.state = msg.state;
                return;
            }
            const cb = msg.seq !== undefined ? root.waiting[msg.seq] : undefined;
            if (cb) {
                delete root.waiting[msg.seq];
                cb(msg);
            } else {
                root.message(msg);
            }
        }
    }
}
