.pragma library

// Made-up mail for the gallery (the mockups' MW1, MR1, M9): no real names,
// addresses or mail. Times relative to `now` (Tuesday, 22 December 09:43).

const now = new Date(2026, 11, 22, 9, 43);
const t = (h, m, daysAgo) => Math.floor(new Date(2026, 11, 22 - (daysAgo ?? 0), h, m).getTime() / 1000);

const accounts = [
    {
        name: "Personal",
        kind: "proton",
        address: "sam.example@proton.me",
        identities: ["sam.example@proton.me", "sam@pm.me"],
        colour: "mauve",
        status: "online",
        unread: 2,
        pending: 0,
        managed: true,
        spellcheck: "en_GB",
        signature: "",
        auth: "file",
        host: "127.0.0.1"
    },
    {
        name: "Work",
        kind: "imap",
        address: "sam@northwind.example",
        identities: ["sam@northwind.example", "team@northwind.example"],
        colour: "teal",
        status: "online",
        unread: 2,
        pending: 0,
        managed: false,
        spellcheck: "de_DE",
        signature: "",
        auth: "password",
        host: "imap.northwind.example"
    },
    {
        name: "Home",
        kind: "imap",
        address: "sam@home.example",
        identities: ["sam@home.example"],
        colour: "peach",
        status: "online",
        unread: 1,
        pending: 0,
        managed: false,
        spellcheck: "",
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

function box(account, path, name, role, kind, unread) {
    return {
        id: account + "/" + path,
        account: account,
        path: path,
        name: name,
        role: role,
        kind: kind ?? "folder",
        unread: unread ?? 0,
        total: 10
    };
}

const mailboxes = [box("Personal", "INBOX", "Inbox", "inbox", "folder", 2), box("Personal", "Archive", "Archive", "archive"), box("Personal", "Sent", "Sent", "sent"), box("Personal", "Drafts", "Drafts", "drafts"), box("Personal", "Spam", "Spam", "spam"), box("Personal", "Trash", "Trash", "trash"), box("Personal", "Folders/Receipts", "Receipts", "custom"), box("Personal", "Labels/Family", "Family", "custom", "tag"), box("Personal", "Labels/Travel", "Travel", "custom", "tag"), box("Work", "INBOX", "Inbox", "inbox", "folder", 2), box("Work", "Sent", "Sent", "sent"), box("Work", "Projects", "Projects", "custom"), box("Home", "INBOX", "Inbox", "inbox", "folder", 1), box("Home", "Sent", "Sent", "sent")];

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
        unread: true
    }), row(2, "Work", "Jonas Becker", "jonas@northwind.example", "Re: Q1 roadmap review", "Agreed on the first two points. For the sync work I'd rather…", t(9, 15), {
        unread: true,
        count: 4,
        attachments: true
    }), row(3, "Home", "Tomás Rivera", "tomas@example.net", "Dinner on Friday?", "We could try the new place by the river, they open at 7…", t(8, 51), {
        unread: true
    }), row(4, "Home", "Orbit Books", "orders@books.example", "Your order has shipped", "Order 20417 is on its way and should arrive on Thursday.", t(8, 30)), row(5, "Work", "Build bot", "ci@northwind.example", "Build 482 passed on master", "All 312 checks passed in 6 min 14 s.", t(7, 58)), row(6, "Personal", "Clara Ortiz", "clara@example.org", "Photos from the hike", "Here are the ones from the ridge, the light was unreal.", t(18, 10, 1), {
        flagged: true,
        attachments: true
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

// A newsletter as the service hands it over (M9): sanitised, the two
// remote images and the tracking pixel held back; adapted = the dark
// theme's surface and text tones, hues kept.
const letterAdapted = '<div style="color: #cad3f5"><table width="100%" cellpadding="16" bgcolor="#2b2f44"><tr><td><h2 style="color: #f0a4a4">Harbour Cinema</h2><p style="color: #c4cbe8">This week on the big screen: three premieres and the silent film night with live piano.</p><table cellpadding="10" bgcolor="#3a3348"><tr><td><b style="color: #f5c2a0">Friday 19:30</b> · The Lighthouse Keeper<br><span style="color: #b8c0e0">Tickets from 9 €, members 7 €.</span></td></tr></table><p><a href="https://cinema.example/program" style="color: #8aadf4">See the whole program</a></p><p style="color: #a5adcb; font-size: 11px">You get this because you joined the newsletter. Unsubscribe any time.</p></td></tr></table></div>';
const letterOriginal = '<table width="100%" bgcolor="#ffffff" cellpadding="12"><tr><td style="color: #000000"><table width="100%" cellpadding="16" bgcolor="#ffffff"><tr><td><h2 style="color: #8a1c1c">Harbour Cinema</h2><p style="color: #333333">This week on the big screen: three premieres and the silent film night with live piano.</p><table cellpadding="10" bgcolor="#fbeee0"><tr><td><b style="color: #a0461c">Friday 19:30</b> · The Lighthouse Keeper<br><span style="color: #555555">Tickets from 9 €, members 7 €.</span></td></tr></table><p><a href="https://cinema.example/program" style="color: #1a73e8">See the whole program</a></p><p style="color: #777777; font-size: 11px">You get this because you joined the newsletter. Unsubscribe any time.</p></td></tr></table></td></tr></table>';

function letter(original) {
    return [Object.assign(msg(9, "Harbour Cinema", "news@cinema.example", ["sam@home.example"], t(8, 0), "This week on the big screen…"), {
            id: "Home:30",
            account: "Home",
            subject: "This week: three premieres",
            unread: true,
            body: {
                text: "",
                html: original ? letterOriginal : letterAdapted,
                blocked: 3,
                allowed: false,
                look: original ? "original" : "adapted",
                missing: false
            }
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
