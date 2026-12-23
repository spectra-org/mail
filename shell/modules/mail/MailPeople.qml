pragma Singleton
pragma ComponentBehavior: Bound

import Quickshell
import QtQuick

// Senders and recipients as Contacts' people (M19): the contact card
// (CC1) of the name pressed, its actions, and Add to contacts with its
// Undo (CA1). The service asks Contacts; the window only runs
// `spectra-contacts app --contact` (Open in Contacts). While sharing the
// card never opens. A gallery sets `person` and `at` directly.
Singleton {
    id: root

    // Contacts answers the card (else Write, Copy and Mail from only).
    readonly property bool offered: Mail.state.contacts ?? false
    property bool open: false
    // The name pressed, in scene coordinates (the card hangs below it).
    property rect at: Qt.rect(0, 0, 0, 0)
    property string address: ""
    // The name the mail's header gave ("Sent as").
    property string headerName: ""
    property var person: null
    // "card", or "existing" (Add to existing: a search over Contacts' people).
    property string mode: "card"
    property var found: []
    property string error: ""
    // The last add while it can be undone: {text, id, address, created}.
    property var added: null
    // Which window shows the card: "view" (the Mail window) or "compose".
    property string place: "view"
    // The compose window's recipients (M22): address → contact ref, null a
    // stranger; an address Contacts never answered is missing. Cleared on
    // every `changed` (an add, Contacts' own changes): `cleared` asks again.
    property var who: ({})
    property var _asking: ({})
    signal cleared

    // A name as a row or header shows it: the contact's, else the header's.
    function shown(contact: var, name: string, address: string): string {
        return contact?.name || name || address || "";
    }

    function show(address: string, name: string, item: Item): void {
        showIn("view", address, name, item);
    }
    function showIn(where: string, address: string, name: string, item: Item): void {
        if (Mail.sharing || !address)
            return;
        place = where;
        const p = item.mapToItem(null, 0, 0);
        at = Qt.rect(p.x, p.y, item.width, item.height);
        root.address = address.toLowerCase();
        headerName = name ?? "";
        person = {
            address: root.address,
            known: false
        };
        mode = "card";
        found = [];
        error = "";
        open = true;
        MailLink.request({
            type: "person",
            address: root.address
        }, m => {
            if (m.type === "person" && m.person.address === root.address)
                root.person = m.person;
        });
    }

    function close(): void {
        open = false;
        mode = "card";
        found = [];
    }

    // Every address of the contact (or this one): the ones Mail from searches.
    function addresses(): var {
        const p = person ?? {};
        return p.known && (p.emails ?? []).length > 0 ? p.emails.map(e => e.value) : [address];
    }

    function write(a: string): void {
        close();
        Mail.compose({
            to: [a]
        });
    }
    function copy(a: string): void {
        Quickshell.clipboardText = a;
        close();
    }
    function mailFrom(): void {
        const q = addresses().map(a => "from:" + a).join(" ");
        close();
        Mail.search(q);
    }
    function openInContacts(id: string): void {
        close();
        Quickshell.execDetached(["spectra-contacts", "app", "--contact", id]);
    }

    // CA1: one press, the contact made from the header's name.
    // Who these recipients ("Name <addr>") are: only the ones not asked yet.
    function whom(list: var): void {
        const want = [];
        for (const m of list ?? []) {
            const i = m.lastIndexOf("<");
            const a = (i >= 0 && m.endsWith(">") ? m.slice(i + 1, -1) : m).trim().toLowerCase();
            if (a.indexOf("@") > 0 && !(a in who) && !_asking[a] && want.indexOf(a) < 0)
                want.push(a);
        }
        if (want.length === 0)
            return;
        const asking = Object.assign({}, _asking);
        want.forEach(a => asking[a] = true);
        _asking = asking;
        MailLink.request({
            type: "whom",
            addresses: want
        }, m => {
            if (m.type !== "whom")
                return;
            const w = Object.assign({}, root.who);
            for (const it of m.items)
                w[it.address] = it.contact ?? null;
            root.who = w;
        });
    }

    // Add to contacts from a recipient's tooltip: as the card's (CA1).
    function addAs(where: string, name: string, address: string): void {
        place = where;
        root.address = address.toLowerCase();
        headerName = name;
        add();
    }

    function add(): void {
        const a = address, name = headerName;
        close();
        MailLink.request({
            type: "person_add",
            name: name,
            address: a
        }, m => root.done(m, "Added " + (name || a) + " to Contacts", a));
    }
    function addTo(c: var): void {
        const a = address;
        close();
        MailLink.request({
            type: "person_add_to",
            id: c.id,
            address: a
        }, m => root.done(m, "Added " + a + " to " + c.name, a));
    }
    function done(m: var, text: string, a: string): void {
        if (m.type !== "person_added") {
            error = m.error || "Contacts did not answer";
            return;
        }
        added = {
            text: text,
            id: m.id,
            address: a,
            created: m.created
        };
    }
    function undo(): void {
        const a = added;
        added = null;
        if (a)
            MailLink.request({
                type: "person_undo",
                id: a.id,
                address: a.address,
                created: a.created
            }, null);
    }
    function find(query: string): void {
        if (query.trim() === "") {
            found = [];
            return;
        }
        MailLink.request({
            type: "person_search",
            query: query
        }, m => {
            if (m.type === "people")
                root.found = m.items;
        });
    }

    // The Undo toast stays 8 s.
    Timer {
        id: hold
        interval: 8000
        onTriggered: root.added = null
    }
    onAddedChanged: {
        if (added)
            hold.restart();
    }
    Timer {
        interval: 6000
        running: root.error !== ""
        onTriggered: root.error = ""
    }
    Connections {
        target: Mail
        function onSharingChanged() {
            if (Mail.sharing)
                root.close();
        }
    }
    Connections {
        target: MailLink
        function onMessage(msg: var) {
            if (msg.type !== "changed")
                return;
            root.who = ({});
            root._asking = ({});
            root.cleared();
        }
    }
}
