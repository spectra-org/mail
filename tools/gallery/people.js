.pragma library

// Made-up contacts for the gallery's M19 pages (CR1, CC1, CA1): which of
// fake.js's senders are Contacts' people, a conversation with a contact
// and a stranger, the cards as the service sends them. `photo(name)`
// gives a fake photo's path (photos/: drawn, no real faces).

const t = (h, m, daysAgo) => Math.floor(new Date(2026, 11, 22 - (daysAgo ?? 0), h, m).getTime() / 1000);

function ref(id, name, photo) {
    return {
        id: "me/contacts/" + id + ".vcf",
        name: name,
        photo: photo ?? ""
    };
}

function data(rows, photo) {
    const known = {
        "maya@example.org": ref("maya", "Maya Lindqvist", photo("maya")),
        "tomas@example.net": ref("tomas", "Tomás Rivera", photo("tomas")),
        "ana@example.org": ref("ana", "Ana Weiss", photo("ana")),
        "clara@example.org": ref("clara", "Clara Ortiz"),
        "jonas@northwind.example": ref("jonas", "Jonas Becker")
    };
    const maya = ref("maya", "Maya Lindqvist", photo("maya"));
    const msg = (i, from, addr, to, date, text, contacts) => ({
                id: "Personal:" + (40 + i),
                account: "Personal",
                from_name: from,
                from_addr: addr,
                snippet: text.slice(0, 60),
                to: to,
                cc: [],
                subject: "Studio photos for the flyer",
                date: date,
                unread: false,
                flagged: false,
                message_id: "c" + i + "@example.org",
                references: [],
                attachments: [],
                contacts: contacts,
                body: {
                    text: text,
                    html: "",
                    blocked: 0,
                    allowed: false,
                    look: "",
                    missing: false
                }
            });
    return {
        // CR1: the contact's name over the header's ("M. Lindqvist").
        rows: rows.map(r => Object.assign({}, r, r.id === "Personal:1" ? {
                from_name: "M. Lindqvist",
                subject: "Studio photos for the flyer"
            } : {}, {
                contact: known[r.from_addr] ?? null
            })),
        thread: [msg(1, "M. Lindqvist", "maya@nordlicht.example", ["me@example.org", "Tomás Rivera <tomas@example.net>"], t(10, 42), "Hi! Here are the four we liked, the second one maybe cropped a bit at the top.\n\nCan you send them on to the printer by Friday?", {
                "maya@nordlicht.example": maya,
                "tomas@example.net": known["tomas@example.net"]
            })],
        stranger: [Object.assign(msg(2, "Elena Rossi", "elena.rossi@verein.example", ["choir@verein.example"], t(9, 15), "Dear all, the hall is booked on Wednesday, so we meet on Thursday at 19:30.", {}), {
                subject: "Choir rehearsal moved to Thursday"
            })],
        maya: {
            address: "maya@nordlicht.example",
            known: true,
            id: maya.id,
            name: "Maya Lindqvist",
            company: "Nordlicht Studio",
            title: "Photographer",
            photo: maya.photo,
            book: "me/contacts",
            writable: true,
            emails: [
                {
                    value: "maya@nordlicht.example",
                    kinds: ["work"]
                },
                {
                    value: "maya.l@mailbox.example",
                    kinds: ["home"]
                }
            ]
        },
        elena: {
            address: "elena.rossi@verein.example",
            known: false
        },
        existing: [
            {
                kind: "contact",
                id: "me/contacts/elena.vcf",
                name: "Elena Rossi",
                address: "elena@rossi-family.example"
            },
            {
                kind: "contact",
                id: "me/contacts/brandt.vcf",
                name: "Elena Brandt",
                address: "e.brandt@mailbox.example"
            }
        ]
    };
}

// The compose window's chips (M22 RC1): who the recipients are, as the
// service's `whom` answers; every kind, and a long list.
function chips(photo) {
    const who = {
        "maya@example.org": ref("maya", "Maya Lindqvist", photo("maya")),
        "marco@bellini.example": ref("marco", "Marco Bellini"),
        "ana@example.org": ref("ana", "Ana Weiss", photo("ana")),
        "tomas@rivera.example": ref("tomas", "Tomás Rivera", photo("tomas")),
        "clara@ortiz.example": ref("clara", "Clara Ortiz"),
        "farah@haddad.example": ref("farah", "Farah Haddad"),
        "sam@northwind.example": null
    };
    const maya = "M. Lindqvist <maya@example.org>", marco = "Marco Bellini <marco@bellini.example>";
    const sam = "sam@northwind.example", bad = "maria.keller@studio";
    return {
        who: who,
        kinds: [maya, marco, sam, bad],
        two: [maya, marco],
        three: [maya, marco, sam],
        many: [maya, marco, "Ana Weiss <ana@example.org>", "Tomás Rivera <tomas@rivera.example>", "Clara Ortiz <clara@ortiz.example>", "Farah Haddad <farah@haddad.example>", sam, "Jonas Becker <jonas@northwind.example>", "Ben Okafor <ben@okafor.example>", "Lena Vogel <lena@vogel.example>", "Priya Nair <priya@nair.example>", "Owen Hart <owen@hart.example>", "Ines Duarte <ines@duarte.example>", "Yuki Sato <yuki@sato.example>", "Mateo Cruz <mateo@cruz.example>", "Nora Berg <nora@berg.example>", "Kofi Mensah <kofi@mensah.example>", "Sofia Rossi <sofia@rossi.example>"],
        group: {
            id: "cat:me/contacts:Maple",
            name: "Maple Street",
            field: "to",
            bcc: true,
            members: ["Ana Weiss <ana@example.org>", "Clara Ortiz <clara@ortiz.example>", "Farah Haddad <farah@haddad.example>", "Tomás Rivera <tomas@rivera.example>", "Ben Okafor <ben@okafor.example>", "Lena Vogel <lena@vogel.example>"],
            dropped: [],
            skipped: ["Oma Lindqvist"],
            open: false
        }
    };
}
