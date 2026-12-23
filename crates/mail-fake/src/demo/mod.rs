//! The demo's mailboxes: conversations over Inbox and Sent, drafts, HTML
//! mail (a newsletter with remote images, a receipt, a booking, a dark one, a forum digest), files,
//! Archive, Trash and a few folders of the user's. Every name, address,
//! shop and text is invented (example.org).

pub mod html;
pub mod mime;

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
const STAY: Who = ("Gästehaus Lindenhof", "buchung@lindenhof.example.org");
const FORUM: Who = ("Example Forum", "summary@forum.example.org");
const TRACKER: Who = ("Tracker", "notifications@tracker.example.org");

const H: i64 = 3600;

/// The boxes besides the standard ones: the user's own folders.
pub fn folders(store: &mut Store, bridge: bool) {
    let names: &[&str] = if bridge {
        &[
            "Folders/Receipts",
            "Folders/Trips/2027",
            "Labels/Family",
            "Labels/Travel",
        ]
    } else {
        &["Projects", "Projects/Atlas", "Receipts"]
    };
    for n in names {
        store.add_box(n, "");
    }
}

/// Writes mail into a store; `thread` starts a conversation that each
/// `say` continues (Re: and References).
struct Seeder<'a> {
    store: &'a mut Store,
    me: Who,
    now: i64,
    tag: &'a str,
    n: u32,
    subject: String,
    refs: Vec<String>,
}

impl Seeder<'_> {
    fn put(
        &mut self,
        b: &str,
        (from, to): (Who, Who),
        subject: &str,
        ago: i64,
        body: Body,
        flags: &[&str],
    ) -> String {
        self.n += 1;
        let id = format!("{}.{}@demo.example.org", self.tag, self.n);
        let m = Mail {
            id: id.clone(),
            from,
            to: vec![to],
            cc: vec![],
            subject: subject.into(),
            date: self.now - ago,
            refs: self.refs.clone(),
            body,
            bulk: [SHOP, CINEMA, NIGHT, STAY].contains(&from),
        };
        self.store.append(b, &m.raw(), flags);
        id
    }

    fn one(
        &mut self,
        b: &str,
        from: Who,
        subject: &str,
        ago: i64,
        body: Body,
        flags: &[&str],
    ) -> String {
        self.refs.clear();
        let to = if from == self.me { JONAS } else { self.me };
        self.put(b, (from, to), subject, ago, body, flags)
    }

    /// A Bridge label on a mail (M16): its copy in `Labels/<name>`.
    fn label(&mut self, id: &str, name: &str) {
        let raw = self
            .store
            .boxes
            .values()
            .flat_map(|b| &b.msgs)
            .find(|m| String::from_utf8_lossy(&m.raw).contains(&format!("Message-ID: <{id}>")));
        let Some(m) = raw.cloned() else { return };
        let flags: Vec<&str> = m.flags.iter().map(String::as_str).collect();
        self.store.append(&format!("Labels/{name}"), &m.raw, &flags);
    }

    fn thread(&mut self, subject: &str) {
        self.subject = subject.into();
        self.refs.clear();
    }

    /// A reply to the conversation left unsent in Drafts (another client's).
    fn draft(&mut self, to: Who, ago: i64, body: Body) {
        let subject = format!("Re: {}", self.subject);
        self.put(
            "Drafts",
            (self.me, to),
            &subject,
            ago,
            body,
            &["\\Seen", "\\Draft"],
        );
    }

    /// The next mail of the conversation: from me into Sent, else Inbox.
    fn say(&mut self, from: Who, to: Who, ago: i64, body: Body, flags: &[&str]) {
        let b = if from == self.me { "Sent" } else { "INBOX" };
        let subject = match self.refs.is_empty() {
            true => self.subject.clone(),
            false => format!("Re: {}", self.subject),
        };
        let id = self.put(b, (from, to), &subject, ago, body, flags);
        self.refs.push(id);
    }
}

fn text(s: &str) -> Body {
    Body::Text(s.replace('\n', "\r\n"))
}

const READ: &[&str] = &["\\Seen"];
const NEW: &[&str] = &[];

/// Fills `store` for `me` (`bridge`: the Proton account's folder names).
/// Work: a conversation of five over Inbox and Sent with a file, a
/// newsletter, a receipt. Proton: one started in Sent, a dark HTML mail,
/// a plain one, a sale, two Bridge labels (M16). Both: drafts, Archive,
/// Trash, the user's folders.
// A table of mail: one line each reads better than rustfmt's columns.
#[rustfmt::skip]
pub fn fill(store: &mut Store, me: Who, now: i64, bridge: bool, tag: &str) {
    folders(store, bridge);
    let mut s = Seeder { store, me, now, tag, n: 0, subject: String::new(), refs: vec![] };
    if bridge {
        s.thread("Dinner on Friday?");
        s.say(me, MAYA, 50 * H, text("Are you around on Friday? The new place by the river opens at 7."), READ);
        s.say(MAYA, me, 47 * H, text("Yes! I'll bring Tomás. 7:30 is better for us.\n\n> Are you around on Friday?"), READ);
        s.say(me, MAYA, 46 * H, text("7:30 it is, table for three."), READ);
        let photo = Body::File("Found the photo from last time, thought you'd like it.".into(), "river.png", "image/png", mime::png());
        s.say(TOMAS, me, 5 * H, photo, NEW);
        let last = s.refs.last().cloned().unwrap_or_default();
        s.label(&last, "Family");
        s.one("INBOX", NIGHT, "Tonight: the long night mix", 8 * H, Body::Html(html::DARK_TEXT.into(), html::dark()), NEW);
        let stay = s.one("INBOX", STAY, "Deine Buchung ist bestätigt", 6 * H, Body::Html(html::BOOKING_TEXT.into(), html::booking()), NEW);
        s.label(&stay, "Travel");
        s.one("INBOX", SHOP, "20% off every paperback this weekend", 9 * H, text("Our winter sale: 20% off every paperback until Sunday."), NEW);
        s.thread("Notes from the reading group");
        s.say(LENA, me, 70 * H, text("We stopped at chapter 9. Next time at mine, bring tea.\n\nLena"), READ);
        s.draft(LENA, 60 * H, text("Chapter 9 was the best so far. About next time:"));
        s.one("Archive", MAYA, "Train tickets for Saturday", 300 * H, text("Seats 41 and 42 on the 9:12."), READ);
        s.one("Folders/Receipts", SHOP, "Your order 19980 has shipped", 500 * H, Body::Html(html::RECEIPT_TEXT.into(), html::receipt()), READ);
        s.one("Folders/Trips/2027", MAYA, "Ferry times", 120 * H, text("The 8:40 ferry is the only one with bikes."), READ);
    } else {
        s.thread("Atlas launch plan");
        s.say(JONAS, me, 30 * H, text("Hi,\n\nhere is the first cut of the launch plan. Could you look at the timeline\nbefore Thursday? The risky part is the data migration in week 2.\n\nJonas"), READ);
        s.say(me, JONAS, 28 * H, text("Looks good. I'd move the migration to week 3 so we have a dry run first.\n\n> The risky part is the data migration in week 2."), READ);
        let plan = Body::File("Agreed with the dry run. Updated plan attached, see page 2.\r\n\r\nPriya".into(), "atlas-plan-v2.pdf", "application/pdf", mime::pdf("Atlas plan v2"));
        s.say(PRIYA, me, 26 * H, plan, &["\\Seen", "\\Flagged"]);
        s.say(me, PRIYA, 25 * H, text("Thanks, that works. I'll book the room for the dry run."), READ);
        s.say(JONAS, me, 2 * H, text("Room is fine. One more thing: can we keep Friday free for fixes?"), NEW);
        s.one("INBOX", CINEMA, "This week at the cinema", 3 * H, Body::Html(html::NEWS_TEXT.into(), html::news()), NEW);
        s.one("INBOX", FORUM, "[Example Forum] Summary", 7 * H, Body::Html(html::DIGEST_TEXT.into(), html::digest()), NEW);
        s.one("INBOX", TRACKER, "Re: [os/installer] Installer loses the disk on the second try (#4211)", 10 * H, Body::Html(html::NOTIFICATION_TEXT.into(), html::notification()), READ);
        s.one("INBOX", STAY, "Deine Buchung ist bestätigt", 6 * H, Body::Html(html::BOOKING_TEXT.into(), html::booking()), NEW);
        s.one("INBOX", NIGHT, "Tonight: the long night mix", 8 * H, Body::Html(html::DARK_TEXT.into(), html::dark()), READ);
        s.one("INBOX", SHOP, "Your order 20417 has shipped", 20 * H, Body::Html(html::RECEIPT_TEXT.into(), html::receipt()), READ);
        s.one("Drafts", me, "Dry run checklist", 4 * H, text("1. Snapshot\n2. Migrate\n3. "), &["\\Seen", "\\Draft"]);
        s.one("Archive", JONAS, "Kick-off notes", 400 * H, text("Notes from the kick-off are in the wiki."), READ);
        s.one("Receipts", SHOP, "Your order 19980 has shipped", 500 * H, Body::Html(html::RECEIPT_TEXT.into(), html::receipt()), READ);
        s.one("Projects/Atlas", PRIYA, "Atlas: open questions", 100 * H, text("Two open questions are at the end of the plan."), READ);
    }
    s.one("Trash", CINEMA, "Last week at the cinema", 200 * H, Body::Html(html::NEWS_TEXT.into(), html::news()), READ);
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
            if bridge {
                assert_eq!(s.boxes["Labels/Family"].msgs.len(), 1);
                assert_eq!(s.boxes["Labels/Travel"].msgs.len(), 1);
            }
        }
    }
}
