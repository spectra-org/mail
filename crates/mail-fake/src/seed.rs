//! Made-up mail: every name, address and text here is invented.

use crate::store::Store;

pub const PEOPLE: [(&str, &str); 10] = [
    ("Maya Lindqvist", "maya@lindqvist.example"),
    ("Jonas Becker", "jonas@northwind.example"),
    ("Tomás Rivera", "tomas@rivera.example"),
    ("Priya Natarajan", "priya@northwind.example"),
    ("Clara Ortiz", "clara@ortiz.example"),
    ("Orbit Books", "orders@orbitbooks.example"),
    ("Build bot", "ci@northwind.example"),
    ("Lena Vogel", "lena@vogel.example"),
    ("Kenji Sato", "kenji@sato.example"),
    ("Harbour Cinema", "news@harbourcinema.example"),
];

pub const SUBJECTS: [&str; 12] = [
    "Train tickets for Saturday",
    "Q1 roadmap review",
    "Dinner on Friday?",
    "Your order has shipped",
    "Build 482 passed on master",
    "Photos from the hike",
    "Design review notes",
    "Flat viewing on Tuesday",
    "Notes from the reading group",
    "This week at the cinema",
    "Invoice 20417",
    "Quick question about the sync work",
];

/// The first eight go with the subjects of the same index.
pub const LINES: [&str; 8] = [
    "I booked the 9:12 one, seats 41 and 42. Can you bring the snacks?",
    "Agreed on the first two points. For the sync work I'd rather wait a week.",
    "We could try the new place by the river, they open at 7.",
    "Order 20417 is on its way and should arrive on Thursday.",
    "All 312 checks passed in 6 min 14 s.",
    "Here are the ones from the ridge, the light was unreal.",
    "Notes from today are attached; two open questions at the end.",
    "Let me know what you think when you have a minute.",
];

/// A plain mail.
pub fn plain(
    from: (&str, &str),
    to: &str,
    subject: &str,
    text: &str,
    date: i64,
    id: &str,
    refs: &[String],
) -> Vec<u8> {
    let mut h = format!(
        "Message-ID: <{id}>\r\nFrom: {} <{}>\r\nTo: {to}\r\nSubject: {subject}\r\nDate: {}\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n",
        from.0,
        from.1,
        rfc2822(date)
    );
    if let Some(last) = refs.last() {
        h.push_str(&format!(
            "In-Reply-To: <{last}>\r\nReferences: {}\r\n",
            refs.iter()
                .map(|r| format!("<{r}>"))
                .collect::<Vec<_>>()
                .join(" ")
        ));
    }
    format!("{h}\r\n{text}\r\n").into_bytes()
}

/// A newsletter in table layout with a light background, remote images
/// and a tracking pixel: what the HTML pipeline must make safe.
pub fn newsletter(from: (&str, &str), to: &str, subject: &str, date: i64, id: &str) -> Vec<u8> {
    let html = format!(
        "<html><head><style>body{{margin:0}} .btn{{background:#1a73e8;color:#ffffff}}</style></head>\
<body style=\"background:#f4f1ea\"><table width=\"100%\" bgcolor=\"#f4f1ea\"><tr><td align=\"center\">\
<table width=\"600\" style=\"background-color:#ffffff;color:#222222;font-family:Georgia,serif\">\
<tr><td style=\"padding:24px\"><img src=\"https://cdn.harbourcinema.example/logo.png\" width=\"120\" alt=\"Harbour Cinema\">\
<h1 style=\"color:#8a1c1c\">{subject}</h1><p>Three new films this week, and the late show is back on Fridays.</p>\
<p><a class=\"btn\" href=\"https://harbourcinema.example/week\" style=\"padding:8px 16px;border-radius:4px\">See the programme</a></p>\
<p style=\"color:#666666;font-size:12px\">You get this because you joined the newsletter.</p>\
<img src=\"https://track.harbourcinema.example/open?u=1\" width=\"1\" height=\"1\"></td></tr></table></td></tr></table>\
<script>alert(1)</script></body></html>"
    );
    format!(
        "Message-ID: <{id}>\r\nFrom: {} <{}>\r\nTo: {to}\r\nSubject: {subject}\r\nDate: {}\r\nMIME-Version: 1.0\r\nContent-Type: text/html; charset=utf-8\r\n\r\n{html}\r\n",
        from.0,
        from.1,
        rfc2822(date)
    )
    .into_bytes()
}

/// `n` mails to `to` over the days before `now`: threads of replies, a
/// newsletter now and then, every third one read, some flagged.
pub fn fill(store: &mut Store, to: &str, now: i64, n: usize, tag: &str) {
    fill_sized(store, to, now, n, tag, 0);
}

/// As `fill`, each plain mail with about `kb` KB of quoted history under
/// it: real mail is that big, and the cache keeps the bodies (the budget
/// probe's list must not grow with them).
pub fn fill_sized(store: &mut Store, to: &str, now: i64, n: usize, tag: &str, kb: usize) {
    let history = quoted(kb);
    let mut i = 0;
    while i < n {
        let p = PEOPLE[i % PEOPLE.len()];
        let subject = SUBJECTS[i % SUBJECTS.len()];
        let date = now - (i as i64) * 2 * 3600 - 600;
        let id = format!("{tag}.{i}@fake.example");
        let flags: &[&str] = match i % 7 {
            0 if i > 0 => &["\\Seen", "\\Flagged"],
            _ if i % 3 == 0 && i > 0 => &["\\Seen"],
            _ if i > 12 => &["\\Seen"],
            _ => &[],
        };
        if p.0 == "Harbour Cinema" {
            store.append("INBOX", &newsletter(p, to, subject, date, &id), flags);
            i += 1;
            continue;
        }
        store.append(
            "INBOX",
            &plain(
                p,
                to,
                subject,
                &format!("{}{history}", LINES[i % LINES.len()]),
                date,
                &id,
                &[],
            ),
            flags,
        );
        // Every fourth one became a conversation.
        if i % 4 == 1 && i + 1 < n {
            let q = PEOPLE[(i + 3) % PEOPLE.len()];
            let rid = format!("{tag}.{i}r@fake.example");
            let text = format!("Sounds good to me.\r\n\r\n> {}", LINES[i % LINES.len()]);
            let raw = plain(
                q,
                to,
                &format!("Re: {subject}"),
                &text,
                date + 900,
                &rid,
                std::slice::from_ref(&id),
            );
            store.append("INBOX", &raw, &[]);
            i += 1;
        }
        i += 1;
    }
}

/// Proton Mail Bridge's tree: `Folders/…` and `Labels/…` under parents
/// that hold no mail, Starred and All Mail.
pub fn bridge_layout(store: &mut Store) {
    for (name, attr) in [
        ("Folders", "\\Noselect"),
        ("Folders/Trips", ""),
        ("Labels", "\\Noselect"),
        ("Labels/Family", ""),
        ("Starred", "\\Flagged"),
        ("All Mail", "\\All"),
        ("Recovered Messages", "\\Noinferiors"),
    ] {
        store.add_box(name, attr);
    }
}

pub fn rfc2822(t: i64) -> String {
    const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let days = t.div_euclid(86400);
    let secs = t.rem_euclid(86400);
    // Civil from days (Howard Hinnant).
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{}, {} {} {} {:02}:{:02}:{:02} +0000",
        DAYS[days.rem_euclid(7) as usize],
        d,
        MONTHS[(m - 1) as usize],
        y,
        secs / 3600,
        secs / 60 % 60,
        secs % 60
    )
}

/// About `kb` KB of a made-up quoted thread ("" for 0).
fn quoted(kb: usize) -> String {
    let mut s = String::new();
    let mut i = 0;
    while s.len() < kb * 1024 {
        s.push_str(&format!("\r\n> {}", LINES[i % LINES.len()]));
        i += 1;
    }
    s
}

/// Proton's categories as Mail's patched Bridge serves them (M24 CS2): the
/// inbox's first mail in Primary, the others in Promotions.
pub fn bridge_categories(store: &mut Store) {
    store.add_box("Categories", "\\Noselect");
    for name in [
        "Primary",
        "Social",
        "Promotions",
        "Updates",
        "Newsletters",
        "Transactions",
        "Forums",
    ] {
        store.add_box(&format!("Categories/{name}"), "\\Noinferiors");
    }
    let inbox: Vec<Vec<u8>> = store.boxes["INBOX"]
        .msgs
        .iter()
        .map(|m| m.raw.clone())
        .collect();
    for (i, raw) in inbox.iter().enumerate() {
        let to = if i == 0 { "Primary" } else { "Promotions" };
        store.append(&format!("Categories/{to}"), raw, &[]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(rfc2822(1_797_932_520), "Tue, 22 Dec 2026 09:42:00 +0000");
        assert_eq!(rfc2822(0), "Thu, 1 Jan 1970 00:00:00 +0000");
    }
}
