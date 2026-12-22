//! The demo's mailboxes: conversations over Inbox and Sent, drafts, HTML
//! mail (a newsletter with remote images, a receipt, a dark one), files,
//! Archive, Trash and a few folders of the user's. Every name, address,
//! shop and text is invented (example.org).

mod html;
mod mime;

use mime::{Body, Mail, Who};

use crate::store::Store;

const MAYA: Who = ("Maya Lindqvist", "maya@lindqvist.example.org");
const JONAS: Who = ("Jonas Becker", "jonas@northwind.example.org");
const PRIYA: Who = ("Priya Natarajan", "priya@northwind.example.org");
const TOMAS: Who = ("Tomás Rivera", "tomas@rivera.example.org");
const LENA: Who = ("Lena Vogel", "lena@vogel.example.org");
const SHOP: Who = ("Orbit Books", "orders@orbitbooks.example.org");
const CINEMA: Who = ("Harbour Cinema", "news@harbourcinema.example.org");
const NIGHT: Who = ("Nightjar Radio", "hello@nightjar.example.org");

const H: i64 = 3600;

/// The boxes besides the standard ones: the user's own folders.
pub fn folders(store: &mut Store, bridge: bool) {
    let names: &[&str] = if bridge {
        &["Folders/Receipts", "Folders/Trips/2027"]
    } else {
        &["Projects", "Projects/Atlas", "Receipts"]
    };
    for n in names {
        store.add_box(n, "");
    }
}

/// Fills `store` for `me` (`bridge`: the Proton account's folder names).
pub fn fill(store: &mut Store, me: Who, now: i64, bridge: bool, tag: &str) {
    folders(store, bridge);
    let receipts = if bridge {
        "Folders/Receipts"
    } else {
        "Receipts"
    };
    let project = if bridge {
        "Folders/Trips/2027"
    } else {
        "Projects/Atlas"
    };
    let mut n = 0;
    let mut id = |what: &str| {
        n += 1;
        format!("{tag}.{what}.{n}@demo.example.org")
    };
    let mut put = |b: &str, m: &Mail, flags: &[&str]| {
        store.append(b, &m.raw(), flags);
    };
    let mail =
        |id: String, from: Who, to: Who, subject: &str, ago: i64, refs: &[String], body: Body| {
            Mail {
                id,
                from,
                to: vec![to],
                cc: vec![],
                subject: subject.into(),
                date: now - ago,
                refs: refs.to_vec(),
                body,
            }
        };
    let text = |s: &str| Body::Text(s.replace('\n', "\r\n"));

    // Work: a conversation of five, both sides (Inbox and Sent), with a
    // file; a newsletter and a receipt. Proton: a conversation started in
    // Sent, a dark HTML mail, a plain one. Each keeps its own mail.
    if !bridge {
        let s = "Atlas launch plan";
        let a = id("atlas");
        put(
            "INBOX",
            &mail(
                a.clone(),
                JONAS,
                me,
                s,
                30 * H,
                &[],
                text(
                    "Hi,\n\nhere is the first cut of the launch plan. Could you look at the timeline\nbefore Thursday? The risky part is the data migration in week 2.\n\nJonas",
                ),
            ),
            &["\\Seen"],
        );
        let b = id("atlas");
        put(
            "Sent",
            &mail(
                b.clone(),
                me,
                JONAS,
                &format!("Re: {s}"),
                28 * H,
                std::slice::from_ref(&a),
                text(
                    "Looks good. I'd move the migration to week 3 so we have a dry run first.\n\n> The risky part is the data migration in week 2.",
                ),
            ),
            &["\\Seen"],
        );
        let c = id("atlas");
        let mut m = mail(
            c.clone(),
            PRIYA,
            me,
            &format!("Re: {s}"),
            26 * H,
            &[a.clone(), b.clone()],
            Body::File(
                "Agreed with the dry run. Updated plan attached, see page 2.\n\nPriya"
                    .replace('\n', "\r\n"),
                "atlas-plan-v2.pdf",
                "application/pdf",
                mime::pdf("Atlas plan v2"),
            ),
        );
        m.cc = vec![JONAS];
        put("INBOX", &m, &["\\Seen", "\\Flagged"]);
        let d = id("atlas");
        put(
            "Sent",
            &mail(
                d.clone(),
                me,
                PRIYA,
                &format!("Re: {s}"),
                25 * H,
                &[a.clone(), b.clone(), c.clone()],
                text("Thanks, that works. I'll book the room for the dry run."),
            ),
            &["\\Seen"],
        );
        put(
            "INBOX",
            &mail(
                id("atlas"),
                JONAS,
                me,
                &format!("Re: {s}"),
                2 * H,
                &[a, b, c, d],
                text("Room is fine. One more thing: can we keep Friday free for fixes?"),
            ),
            &[],
        );
    }
    if bridge {
        let s = "Dinner on Friday?";
        let a = id("dinner");
        put(
            "Sent",
            &mail(
                a.clone(),
                me,
                MAYA,
                s,
                50 * H,
                &[],
                text("Are you around on Friday? The new place by the river opens at 7."),
            ),
            &["\\Seen"],
        );
        let b = id("dinner");
        put(
            "INBOX",
            &mail(
                b.clone(),
                MAYA,
                me,
                &format!("Re: {s}"),
                47 * H,
                std::slice::from_ref(&a),
                text(
                    "Yes! I'll bring Tomás. 7:30 is better for us.\n\n> Are you around on Friday?",
                ),
            ),
            &["\\Seen"],
        );
        let c = id("dinner");
        put(
            "Sent",
            &mail(
                c.clone(),
                me,
                MAYA,
                &format!("Re: {s}"),
                46 * H,
                &[a.clone(), b.clone()],
                text("7:30 it is, table for three."),
            ),
            &["\\Seen"],
        );
        put(
            "INBOX",
            &mail(
                id("dinner"),
                TOMAS,
                me,
                &format!("Re: {s}"),
                5 * H,
                &[a, b, c],
                Body::File(
                    "Found the photo from last time, thought you'd like it.".into(),
                    "river.png",
                    "image/png",
                    mime::png(),
                ),
            ),
            &[],
        );
    }
    if !bridge {
        put(
            "INBOX",
            &mail(
                id("news"),
                CINEMA,
                me,
                "This week at the cinema",
                3 * H,
                &[],
                Body::Html(html::NEWS_TEXT.into(), html::news()),
            ),
            &[],
        );
        put(
            "INBOX",
            &mail(
                id("order"),
                SHOP,
                me,
                "Your order 20417 has shipped",
                20 * H,
                &[],
                Body::Html(html::RECEIPT_TEXT.into(), html::receipt()),
            ),
            &["\\Seen"],
        );
    }
    if bridge {
        put(
            "INBOX",
            &mail(
                id("radio"),
                NIGHT,
                me,
                "Tonight: the long night mix",
                8 * H,
                &[],
                Body::Html(html::DARK_TEXT.into(), html::dark()),
            ),
            &[],
        );
        put(
            "INBOX",
            &mail(
                id("book"),
                LENA,
                me,
                "Notes from the reading group",
                70 * H,
                &[],
                text("We stopped at chapter 9. Next time at mine, bring tea.\n\nLena"),
            ),
            &["\\Seen"],
        );
    }

    // Drafts, Archive, Trash and the user's folders.
    put(
        "Drafts",
        &mail(
            id("draft"),
            me,
            LENA,
            "Re: Notes from the reading group",
            60 * H,
            &[],
            text("Chapter 9 was the best so far. About next time:"),
        ),
        &["\\Seen", "\\Draft"],
    );
    put(
        "Drafts",
        &mail(
            id("draft"),
            me,
            PRIYA,
            "Dry run checklist",
            4 * H,
            &[],
            text("1. Snapshot\n2. Migrate\n3. "),
        ),
        &["\\Seen", "\\Draft"],
    );
    put(
        "Archive",
        &mail(
            id("old"),
            JONAS,
            me,
            "Kick-off notes",
            400 * H,
            &[],
            text("Notes from the kick-off are in the wiki."),
        ),
        &["\\Seen"],
    );
    put(
        "Archive",
        &mail(
            id("old"),
            MAYA,
            me,
            "Train tickets for Saturday",
            300 * H,
            &[],
            text("Seats 41 and 42 on the 9:12."),
        ),
        &["\\Seen"],
    );
    put(
        "Trash",
        &mail(
            id("bin"),
            CINEMA,
            me,
            "Last week at the cinema",
            200 * H,
            &[],
            Body::Html(html::NEWS_TEXT.into(), html::news()),
        ),
        &["\\Seen"],
    );
    put(
        receipts,
        &mail(
            id("rcpt"),
            SHOP,
            me,
            "Your order 19980 has shipped",
            500 * H,
            &[],
            Body::Html(html::RECEIPT_TEXT.into(), html::receipt()),
        ),
        &["\\Seen"],
    );
    put(
        project,
        &mail(
            id("proj"),
            PRIYA,
            me,
            "Atlas: open questions",
            100 * H,
            &[],
            text("Two open questions are at the end of the plan."),
        ),
        &["\\Seen"],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_box_has_mail() {
        for bridge in [false, true] {
            let mut s = Store::standard();
            fill(
                &mut s,
                ("Sam Carter", "me@x.example.org"),
                1_800_000_000,
                bridge,
                "t",
            );
            for b in ["INBOX", "Sent", "Drafts", "Archive", "Trash"] {
                assert!(!s.boxes[b].msgs.is_empty(), "{b} ({bridge})");
            }
            let all: Vec<String> = s.boxes["INBOX"]
                .msgs
                .iter()
                .map(|m| String::from_utf8_lossy(&m.raw).into_owned())
                .collect();
            assert!(all.iter().any(|r| r.contains("text/html")));
            assert!(all.iter().any(|r| r.contains("References: <")));
        }
    }
}
