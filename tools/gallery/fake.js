.pragma library

// Made-up mail for the gallery (the mockups' MW1, MR1, M9): no real names,
// addresses or mail. Times relative to `now` (Tuesday, 22 December 09:43).

const now = new Date(2026, 11, 22, 9, 43);
const t = (h, m, daysAgo) => Math.floor(new Date(2026, 11, 22 - (daysAgo ?? 0), h, m).getTime() / 1000);

const accounts = [
    {
        name: "Personal",
        kind: "proton",
        manage: {
            folders: true,
            nest: true,
            labels: true
        },
        address: "sam.example@proton.me",
        identities: ["sam.example@proton.me", "sam@pm.me"],
        colour: "mauve",
        status: "online",
        unread: 2,
        pending: 0,
        managed: true,
        signature: "",
        auth: "file",
        host: "127.0.0.1"
    },
    {
        name: "Work",
        kind: "imap",
        manage: {
            folders: true,
            nest: true,
            labels: false
        },
        address: "sam@northwind.example",
        identities: ["sam@northwind.example", "team@northwind.example"],
        colour: "teal",
        status: "online",
        unread: 2,
        pending: 0,
        managed: false,
        signature: "",
        auth: "password",
        host: "imap.northwind.example"
    },
    {
        name: "Home",
        kind: "imap",
        manage: {
            folders: true,
            nest: true,
            labels: false
        },
        address: "sam@home.example",
        identities: ["sam@home.example"],
        colour: "peach",
        status: "online",
        unread: 1,
        pending: 0,
        managed: false,
        signature: "",
        auth: "password",
        host: "mail.home.example"
    }
];

const views = [
    {
        id: "unified:inbox",
        name: "Inbox",
        icon: "inbox",
        unread: 5
    },
    {
        id: "unread",
        name: "Unread",
        icon: "mark_email_unread",
        unread: 5
    },
    {
        id: "flagged",
        name: "Starred",
        icon: "star",
        unread: 0
    },
    {
        id: "unified:drafts",
        name: "Drafts",
        icon: "draft",
        unread: 0
    },
    {
        id: "unified:sent",
        name: "Sent",
        icon: "send",
        unread: 0
    },
    {
        id: "view:0",
        name: "Work today",
        icon: "filter_list",
        unread: 2
    }
];

function box(account, path, name, role, kind, unread, total) {
    return {
        id: account + "/" + path,
        account: account,
        path: path,
        name: name,
        role: role,
        kind: kind ?? "folder",
        unread: unread ?? 0,
        total: total ?? 10
    };
}

const mailboxes = [box("Personal", "INBOX", "Inbox", "inbox", "folder", 2), box("Personal", "Archive", "Archive", "archive"), box("Personal", "Sent", "Sent", "sent"), box("Personal", "Drafts", "Drafts", "drafts", "folder", 0, 1), box("Personal", "Spam", "Spam", "spam", "folder", 3), box("Personal", "Trash", "Trash", "trash"), box("Personal", "Folders/Receipts", "Receipts", "custom"), box("Personal", "Folders/Travel plans", "Travel plans", "custom", "folder", 1), box("Personal", "Folders/Travel plans/2026", "Travel plans/2026", "custom"), box("Personal", "Labels/Family", "Family", "custom", "tag", 1), box("Personal", "Labels/Travel", "Travel", "custom", "tag"), box("Work", "INBOX", "Inbox", "inbox", "folder", 2), box("Work", "Sent", "Sent", "sent"), box("Work", "Projects", "Projects", "custom"), box("Home", "INBOX", "Inbox", "inbox", "folder", 1), box("Home", "Sent", "Sent", "sent")];

function row(i, account, from, addr, subject, snippet, date, extra) {
    return Object.assign({
        id: account + ":" + i,
        account: account,
        thread: "t" + i,
        from_name: from,
        from_addr: addr,
        subject: subject,
        snippet: snippet,
        date: date,
        unread: false,
        flagged: false,
        attachments: false,
        count: 1
    }, extra ?? {});
}

const rows = [row(1, "Personal", "Maya Lindqvist", "maya@example.org", "Train tickets for Saturday", "I booked the 9:12 one, seats 41 and 42. Can you bring the…", t(9, 42), {
        unread: true,
        labels: ["Personal/Labels/Travel", "Personal/Labels/Family"]
    }), row(2, "Work", "Jonas Becker", "jonas@northwind.example", "Re: Q1 roadmap review", "Agreed on the first two points. For the sync work I'd rather…", t(9, 15), {
        unread: true,
        count: 4,
        attachments: true
    }), row(3, "Home", "Tomás Rivera", "tomas@example.net", "Dinner on Friday?", "We could try the new place by the river, they open at 7…", t(8, 51), {
        unread: true
    }), row(4, "Home", "Orbit Books", "orders@books.example", "Your order has shipped", "Order 20417 is on its way and should arrive on Thursday.", t(8, 30)), row(5, "Work", "Build bot", "ci@northwind.example", "Build 482 passed on master", "All 312 checks passed in 6 min 14 s.", t(7, 58)), row(6, "Personal", "Clara Ortiz", "clara@example.org", "Photos from the hike", "Here are the ones from the ridge, the light was unreal.", t(18, 10, 1), {
        flagged: true,
        attachments: true,
        labels: ["Personal/Labels/Family"]
    }), row(7, "Work", "Priya Natarajan", "priya@northwind.example", "Design review notes", "Notes from today attached; two open questions at the end.", t(16, 20, 1), {
        flagged: true,
        attachments: true,
        count: 2
    }), row(8, "Personal", "Ana Weiss", "ana@example.org", "Heating maintenance visit", "The technician comes on the 8th between 10 and 12.", t(11, 5, 1)), row(9, "Home", "Riverside Runners", "club@runners.example", "Sunday route change", "The bridge is closed, so we start at the north gate instead.", t(10, 0, 3)), row(10, "Personal", "Leo Fischer", "leo@example.org", "Board games night", "Bring your copy if you still have it, we're six this time.", t(19, 30, 3))];

function msg(i, from, addr, to, date, snippet, extra) {
    return Object.assign({
        id: "Work:" + (20 + i),
        account: "Work",
        from_name: from,
        from_addr: addr,
        snippet: snippet,
        to: to,
        cc: [],
        subject: "Re: Q1 roadmap review",
        date: date,
        unread: false,
        flagged: false,
        message_id: "m" + i + "@northwind.example",
        references: [],
        attachments: []
    }, extra ?? {});
}

const text = "Agreed on the first two points. For the sync work I'd rather start with the outbox, so offline edits stop getting lost; search can follow in February.\n\nI've put the updated plan in the attached file. Can you both have a look before Thursday's review?\n\nJonas";

const thread = [msg(1, "Jonas Becker", "jonas@northwind.example", ["Team roadmap <roadmap@northwind.example>"], t(16, 2, 4), "Here's the draft for Q1: three themes, sync first…"), msg(2, "Priya Natarajan", "priya@northwind.example", ["Jonas Becker <jonas@northwind.example>"], t(17, 20, 4), "Looks good. I'd move search up, people keep asking for it…"), msg(3, "Sam Example", "sam@northwind.example", ["Jonas Becker <jonas@northwind.example>", "priya@northwind.example"], t(10, 5, 1), "Fine with both, as long as the cache lands before search."), msg(4, "Jonas Becker", "jonas@northwind.example", ["sam@northwind.example", "priya@northwind.example"], t(9, 15), text.slice(0, 80), {
        unread: true,
        attachments: [
            {
                name: "Q1-roadmap-v3.pdf",
                mime: "application/pdf",
                size: 217088
            }
        ],
        body: {
            text: text,
            html: "",
            blocked: 0,
            allowed: false,
            look: "",
            missing: false
        }
    })];

// One HTML mail as the service paints it (M14): `body` from the demo's
// mail through the real pipeline (render.sh writes them, GALLERY_HTML).
function letter(body, name, addr, subject) {
    return [Object.assign(msg(9, name, addr, ["sam@home.example"], t(8, 0), subject), {
            id: "Home:30",
            account: "Home",
            subject: subject,
            unread: true,
            body: body
        })];
}

const found = {
    kind: "proton",
    source: "known",
    provider: "Proton Mail",
    imap: null,
    smtp: null,
    username: "sam.example@proton.me",
    needs: ["bridge_password"],
    note: "Through Proton Mail Bridge (a paid Proton plan): use the Bridge password Bridge shows for this address."
};

const foundImap = {
    kind: "imap",
    source: "ispdb",
    provider: "Northwind Mail",
    imap: {
        host: "imap.northwind.example",
        port: 993,
        security: "tls"
    },
    smtp: {
        host: "smtp.northwind.example",
        port: 465,
        security: "tls"
    },
    username: "",
    needs: ["password"],
    note: ""
};

// Groups of Contacts in a new mail (CG3): Family unfolded, Maya left out,
// Oma without an address; Board games folded, to Bcc.
var groups = [
    {
        id: "cat:me/contacts:Family",
        name: "Family",
        field: "to",
        bcc: true,
        members: ["Ana Weiss <ana.weiss@example.org>", "Clara Ortiz <clara.ortiz@example.net>", "Maya Lindqvist <maya.lindqvist@example.net>", "Tomás Rivera <tomas.rivera@example.com>"],
        dropped: ["maya.lindqvist@example.net"],
        skipped: ["Oma Lindqvist"],
        open: true
    },
    {
        id: "cat:me/contacts:Board games",
        name: "Board games",
        field: "to",
        bcc: false,
        members: ["Ben Okafor <ben@okafor.example>", "Maya Lindqvist <maya.lindqvist@example.net>"],
        dropped: [],
        skipped: [],
        open: false
    }
];

var completions = [
    {
        kind: "group",
        id: "cat:me/contacts:Family",
        name: "Family",
        members: 5,
        with_email: 4
    },
    {
        kind: "contact",
        name: "Farah Haddad",
        address: "farah@haddad.example"
    },
    {
        kind: "seen",
        name: "",
        address: "fanmail@radio.example"
    }
];

// Completion as the service sends it with Contacts (M19): a contact with a
// photo, one without, a group, an address only seen in mail.
function contactCompletions(photo) {
    return [
        {
            kind: "contact",
            id: "me/contacts/maya.vcf",
            name: "Maya Lindqvist",
            address: "maya@example.org",
            photo: photo("maya")
        },
        {
            kind: "contact",
            id: "me/contacts/marco.vcf",
            name: "Marco Bellini",
            address: "marco@bellini.example"
        },
        {
            kind: "group",
            id: "cat:me/contacts:Maple",
            name: "Maple Street",
            members: 7,
            with_email: 6
        },
        {
            kind: "seen",
            name: "",
            address: "maria.keller@studio.example"
        }
    ];
}

// A labelled conversation of the Proton account (M16 LB1a).
const labelled = [msg(30, "Maya Lindqvist", "maya@example.org", ["Sam Example <sam.example@proton.me>"], t(9, 42), "I booked the 9:12 one, seats 41 and 42. Can you bring the snacks? I'll bring the cards.", {
        id: "Personal:1",
        account: "Personal",
        subject: "Train tickets for Saturday",
        unread: true,
        labels: ["Personal/Labels/Travel", "Personal/Labels/Family"],
        body: {
            text: "I booked the 9:12 one, seats 41 and 42. Can you bring the snacks? I'll bring the cards.\n\nMaya",
            html: "",
            blocked: 0,
            allowed: false,
            look: "",
            missing: false
        }
    })];

// The compose window's text with two misspellings (ComposeSpell).
var spellText = "Hi Mira,\n\nthanks for the recomendation, I'll bring the documnets on Friday.\nThe slides are at https://example.org/q4-draft.\n\n> Could you send me the docuemnts before?";
var spellWrong = {
    recomendation: ["recommendation", "commendation"],
    documnets: ["documents", "document's"]
};
// The words the fake checker marks: [start, end] of each, quoted lines skipped.
function spellRanges(text) {
    var out = [];
    var quoted = text.indexOf("\n>");
    for (var w in spellWrong) {
        var at = text.indexOf(w);
        if (at >= 0 && (quoted < 0 || at < quoted))
            out.push([at, at + w.length]);
    }
    return out;
}

// Proton's categories as Mail's patched Bridge serves them (M24).
const categoryBoxes = ["Primary", "Social", "Promotions", "Newsletters"].map(n => box("Personal", "Categories/" + n, n, "custom", "category"));
