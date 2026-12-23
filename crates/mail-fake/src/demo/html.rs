//! The demo's HTML mail, each with its plain part: what real senders do
//! (table layout, inline styles, remote images, a pixel, a dark design).

pub const NEWS_TEXT: &str =
    "This week at Harbour Cinema: three new films, and the late show is back on Fridays.";

pub fn news() -> String {
    "<html><head><style>body{margin:0} .btn{background:#1a73e8;color:#ffffff} .ghost{color:#8a1c1c;border:1px solid #8a1c1c}\
.header{background:#8a1c1c;color:#fbeee0} .header h1{color:#ffffff}</style></head>\
<body style=\"background:#f4f1ea\"><div style=\"display:none;max-height:0\">Three new films and the late show on Fridays</div>\
<table width=\"100%\" bgcolor=\"#f4f1ea\"><tr><td align=\"center\">\
<table width=\"600\" style=\"background-color:#ffffff;color:#222222;font-family:Georgia,serif\">\
<tr><td class=\"header\" style=\"padding:20px 24px\"><img src=\"https://cdn.harbourcinema.example.org/logo.png\" width=\"120\" height=\"40\" alt=\"Harbour Cinema\">\
<h1>This week at the cinema</h1><p>Premieres, the late show and a silent film night.</p></td></tr>\
<tr><td style=\"padding:24px\"><img src=\"https://cdn.harbourcinema.example.org/poster-week.jpg\" width=\"552\" height=\"240\" alt=\"This week's films\">\
<p>Three new films this week, and the late show is back on Fridays.</p>\
<table width=\"100%\"><tr><td width=\"276\"><b>The Lighthouse Keeper</b><br>Thu 19:00, Fri 21:30</td>\
<td width=\"276\"><b>Salt and Stone</b><br>Fri 18:00, Sat 20:00</td></tr></table>\
<p><a class=\"btn\" href=\"https://harbourcinema.example.org/week\" style=\"padding:8px 16px;border-radius:4px\">See the programme</a></p>\
<p><a class=\"ghost\" href=\"https://harbourcinema.example.org/members\" style=\"padding:8px 16px\">Become a member</a></p>\
<p style=\"color:#999999;font-size:12px\">You get this because you joined the newsletter. <a href=\"https://harbourcinema.example.org/unsubscribe\">Unsubscribe</a></p>\
<img src=\"https://track.harbourcinema.example.org/open?u=1\" width=\"1\" height=\"1\"></td></tr></table></td></tr></table>\
<script>alert(1)</script></body></html>"
        .into()
}

pub const RECEIPT_TEXT: &str =
    "Order 20417 has shipped. 2 items, total 41.80 EUR. Arrives Thursday.";

pub fn receipt() -> String {
    let row = |item: &str, qty: u32, price: &str| {
        format!(
            "<tr><td style=\"padding:6px 0;border-bottom:1px solid #e5e5e5\">{item}</td>\
<td align=\"center\" style=\"border-bottom:1px solid #e5e5e5\">{qty}</td>\
<td align=\"right\" style=\"border-bottom:1px solid #e5e5e5\">{price}</td></tr>"
        )
    };
    format!(
        "<html><body style=\"font-family:Helvetica,Arial,sans-serif;color:#1f2933\">\
<table width=\"560\" cellpadding=\"0\" cellspacing=\"0\" style=\"margin:0 auto\">\
<tr><td style=\"padding:16px 0;font-size:20px;font-weight:bold;color:#0b6e4f\">Orbit Books</td></tr>\
<tr><td><p>Good news: order <b>20417</b> has shipped and arrives on <b>Thursday</b>.</p>\
<table width=\"100%\" cellspacing=\"0\" style=\"font-size:14px\">\
<tr style=\"color:#7b8794;text-align:left\"><th>Item</th><th>Qty</th><th align=\"right\">Price</th></tr>\
{}{}{}\
<tr><td colspan=\"2\" style=\"padding-top:8px\"><b>Total</b></td><td align=\"right\" style=\"padding-top:8px\"><b>41.80 EUR</b></td></tr>\
</table><p style=\"font-size:12px;color:#7b8794\">Tracking number OB-20417-NL. Questions? Reply to this mail.</p></td></tr></table></body></html>",
        row("A Field Guide to Clouds", 1, "18.90 EUR"),
        row("Notebook, dotted, A5", 2, "17.00 EUR"),
        row("Shipping", 1, "5.90 EUR"),
    )
}

pub const DARK_TEXT: &str = "Tonight from 22:00: the long night mix, four hours without talk.";

pub fn dark() -> String {
    "<html><body style=\"background:#0d0d12;color:#e6e6f0;margin:0\">\
<table width=\"100%\" bgcolor=\"#0d0d12\"><tr><td align=\"center\" style=\"padding:32px\">\
<table width=\"520\" style=\"background:#17172a;border-radius:12px;color:#e6e6f0;font-family:Verdana,sans-serif\">\
<tr><td style=\"padding:28px\"><p style=\"color:#9d8cff;letter-spacing:3px;font-size:12px\">NIGHTJAR RADIO</p>\
<h1 style=\"color:#ffffff;margin:0 0 12px\">The long night mix</h1>\
<p>Tonight from 22:00: four hours of slow electronic music without talk.</p>\
<p><a href=\"https://nightjar.example.org/live\" style=\"background:#9d8cff;color:#0d0d12;padding:10px 18px;border-radius:20px;text-decoration:none\">Listen live</a></p>\
</td></tr></table></td></tr></table></body></html>"
        .into()
}

pub const BOOKING_TEXT: &str =
    "Deine Buchung im Gästehaus Lindenhof ist bestätigt. Gesamtkosten € 187,66.";

/// A booking confirmation (German, like the user's): a light design with
/// its own dark-mode rules, colours in classes, a grey payment box with a
/// bold total and two link buttons, a hidden preheader.
pub fn booking() -> String {
    "<!DOCTYPE html><html><head><meta name=\"color-scheme\" content=\"light dark\">\
<style>:root{color-scheme:light dark} body{background:#f5f5f5;color:#1a1a1a;font-family:BlinkMacSystemFont,-apple-system,Segoe UI,Roboto,Helvetica,Arial,sans-serif}\
.card{background:#ffffff} .muted{color:#6b6b6b} .box{background-color:#f2f2f2} .box td{color:#1a1a1a}\
td.label{color:#595959} .total{font-weight:bold;font-size:18px} .h{color:#1a1a1a;font-size:20px;font-weight:bold}\
.pay{background:#006ce4;color:#ffffff;padding:12px 16px;border-radius:4px;text-decoration:none;font-weight:bold}\
.details{color:#006ce4;border:1px solid #006ce4;padding:11px 16px;border-radius:4px;text-decoration:none}\
@media (prefers-color-scheme: dark){body,.card{background:#1a1a1a!important;color:#ffffff!important} .box{background:#262626!important}}</style></head>\
<body><span style=\"display:none;font-size:0;max-height:0\">Deine Buchung ist bestätigt: Zahlungsinformationen</span>\
<table width=\"100%\" cellpadding=\"0\" cellspacing=\"0\"><tr><td align=\"center\" style=\"padding:24px 0\">\
<table class=\"card\" width=\"640\" cellpadding=\"0\" cellspacing=\"0\"><tr><td style=\"padding:32px\">\
<img src=\"https://static.lindenhof.example.org/logo.png\" width=\"140\" height=\"32\" alt=\"Gästehaus Lindenhof\">\
<h1 class=\"h\">Deine Buchung ist bestätigt</h1>\
<p>Hallo Sam, vielen Dank für deine Buchung vom 12. bis 15. Januar 2027. Die Unterkunft freut sich auf dich.</p>\
<table class=\"box\" width=\"100%\" cellpadding=\"16\" cellspacing=\"0\"><tr><td colspan=\"2\" class=\"h\" style=\"font-size:16px\">Zahlungsinformationen</td></tr>\
<tr><td class=\"label\">Gesamtkosten</td><td align=\"right\" class=\"total\">€ 187,66</td></tr>\
<tr><td class=\"label\">Anstehende Zahlungen insgesamt</td><td align=\"right\">€ 187,66</td></tr>\
<tr><td class=\"label\">Insgesamt bezahlt</td><td align=\"right\">€ 0,00</td></tr></table>\
<p style=\"margin-top:24px\"><a class=\"pay\" href=\"https://lindenhof.example.org/pay\">Jetzt bezahlen</a></p>\
<p><a class=\"details\" href=\"https://lindenhof.example.org/payment\">Zahlungsangaben anzeigen</a></p>\
<p class=\"muted\" style=\"font-size:12px\">Gästehaus Lindenhof · Lindenweg 4 · 12345 Beispielstadt</p>\
</td></tr></table></td></tr></table>\
<img src=\"https://t.lindenhof.example.org/o.gif\" width=\"1\" height=\"1\" alt=\"\"></body></html>"
        .into()
}

pub const DIGEST_TEXT: &str = "Since your last visit: 28 new topics, 75 new users. Popular topics: Flakes in the graphical installer, Lix 2.94 is out.";

/// A forum digest, built like Discourse's summary mail (made-up forum and
/// text): a three-column body (empty side spacers, the 650 px content
/// cell between them, the spacers' top 400 px painted in the accent
/// colour to make one band with the header), `<center>` headings, topic
/// cards of several tables each, avatars and icons as small remote
/// pictures whose alt text repeats the name or the count's meaning,
/// floats, a "Read More" button.
pub fn digest() -> String {
    const ACCENT: &str = "background-color:#0088cc;color:#ffffff;text-decoration:none";
    let spacer = format!(
        "<td class=\"side-spacer\" style=\"vertical-align:top;padding:0;\"><div class=\"with-accent-colors\">\
<table class=\"spacer with-accent-colors\" style=\"border-spacing:0;padding:0;width:100%;{ACCENT}\"><tbody><tr>\
<td height=\"400px\" style=\"height:400px;border-collapse:collapse!important;margin:0;mso-line-height-rule:exactly;padding:0;\">&nbsp;</td>\
</tr></tbody></table></div></td>"
    );
    #[allow(clippy::too_many_arguments)]
    fn topic(
        cat: &str,
        colour: &str,
        date: &str,
        title: &str,
        who: &str,
        excerpt: &str,
        likes: u32,
        replies: u32,
    ) -> String {
        const ACCENT: &str = "background-color:#0088cc;color:#ffffff;text-decoration:none";
        format!(
            "<table class=\"digest-topic popular-topic with-dir\" style=\"width:100%;background-color:#ffffff\"><tbody><tr>\
<td class=\"digest-topic-category\" style=\"margin:0;padding:0 0 0 16px;vertical-align:top;\"><p style=\"color:#8f8f8f;line-height:1.3;margin: 20px 0 0 0;\">\
<span class=\"badge-category\" style=\"color:#8f8f8f;font-size:14px\"><span style=\"background-color:#{colour};display:inline-block;width:10px;height:10px\"></span> {cat}</span></p></td>\
<td style=\"margin:0;padding:0 16px 0 0;text-align:right;vertical-align:top;\"><p class=\"text-right digest-created-at\" style=\"color:#8f8f8f;line-height:1.3;margin:20px 0 0 0;font-weight:400;\">{date}</p></td>\
</tr></tbody></table>\
<table class=\"digest-topic-title-wrapper\" style=\"vertical-align:top;width:100%;background-color:#ffffff\"><tbody><tr><td style=\"padding:10px 16px 8px 16px;width:100%;\">\
<h2 class=\"digest-topic-title\" style=\"font-size:18px;font-weight:400;line-height:1.3;margin:0;padding:0;word-wrap:normal\">\
<a href=\"https://forum.example.org/t/{who}\" style=\"font-weight:400;line-height:1.3;margin:0;padding:0;text-decoration:none;color:#0a0a0a\"><strong>{title}</strong></a></h2></td></tr></tbody></table>\
<table class=\"digest-topic-title-wrapper\" style=\"padding:0;position:relative;vertical-align:top;width:100%;background-color:#ffffff\"><tbody><tr>\
<td class=\"digest-topic-op\" style=\"color:#0a0a0a;line-height:1.3;margin:0 auto;padding:0 16px 8px 16px;width:50px;vertical-align:top;\">\
<img src=\"https://forum.example.org/user_avatar/{who}/100.png\" style=\"border-radius:50%;clear:both;display:block;float:none;height:50px;width:50px;margin:0;max-width:100%;outline:0;\" align=\"center\" alt=\"{who}\"></td>\
<td style=\"color:#0a0a0a;padding:0 16px 0 0;vertical-align:top;\"><p class=\"digest-topic-name\" style=\"color:inherit;font-size:14px;font-weight:400;line-height:1.3;margin:0 0 8px 0;padding:0;\">{who}</p></td>\
</tr></tbody></table>\
<table class=\"digest-topic-body\" style=\"border-bottom:1px solid #f3f3f3;padding:0;vertical-align:top;width:100%;background-color:#ffffff\"><tbody><tr>\
<td class=\"post-excerpt\" style=\"color:#0a0a0a;font-size:14px;padding:0 16px 0 16px;width:100%;font-weight:normal;\">\
<p style=\"background-color:#f8f8f8;padding:12px;margin:0\">{excerpt}</p></td></tr></tbody></table>\
<table class=\"digest-topic-stats\" style=\"padding:0;vertical-align:top;width:100%; padding-top:20px;background-color:#ffffff\"><tbody><tr>\
<td class=\"digest-topic-stat\" style=\"padding:20px 8px 16px 16px;white-space:nowrap;vertical-align:top;width:75px\">\
<img class=\"digest-icon\" src=\"https://forum.example.org/images/emails/heart.png\" style=\"display:inline-block;float:left;height:20px;width:20px;margin:0;\" alt=\"likes\">\
<span style=\"color:#8f8f8f;float:left;line-height:1.3;margin:0 5px 10px 5px;padding:0;font-weight:400;\">&nbsp;{likes}</span></td>\
<td class=\"digest-topic-stat\" style=\"padding:20px 8px 16px 8px;white-space:nowrap;vertical-align:top;width:75px\">\
<img class=\"digest-icon\" src=\"https://forum.example.org/images/emails/comment.png\" style=\"display:inline-block;float:left;height:20px;width:20px;margin:0;\" alt=\"replies\">\
<span style=\"color:#8f8f8f;float:left;line-height:1.3;margin:0 5px 10px 5px;padding:0;font-weight:400;\">&nbsp;{replies}</span></td>\
<td class=\"digest-read-more-wrap\" style=\"line-height:1.3;padding:16px 16px 16px 8px;text-align:right;white-space:nowrap;vertical-align:top;\">\
<a href=\"https://forum.example.org/t/{who}\" class=\"digest-button with-accent-colors\" style=\"width:100%;text-decoration:none;padding:8px 16px;white-space:nowrap;{ACCENT}\">Read More</a></td>\
</tr></tbody></table>\
<div style=\"background-color:#f3f3f3;\"><table class=\"spacer\" style=\"padding:0;width:100%;background-color:#f3f3f3\"><tbody><tr>\
<td height=\"20px\" style=\"line-height:20px;margin:0;padding:0;\">&#xA0;</td></tr></tbody></table></div>"
        )
    }
    format!(
        "<!DOCTYPE html><html><head><style>@media only screen and (max-width:900px){{table.body .side-spacer{{width:2.5%!important}}}}</style></head>\
<body style=\"margin:0;padding:0;background-color:#f3f3f3\"><div class=\"summary-email\">\
<span class=\"preheader\" style=\"display:none!important;color:#f3f3f3;font-size:1px;line-height:1px;max-height:0;max-width:0;mso-hide:all!important;opacity:0;overflow:hidden;visibility:hidden\">28 new topics since your last visit</span>\
<table width=\"100%\" class=\"digest-header text-header\" style=\"background-color:#ffffff;\"><tr><td></td>\
<td width=\"650\" align=\"center\" style=\"text-align: center;padding: 20px 0; font-family:Arial,sans-serif;\">\
<a href=\"https://forum.example.org\" style=\"color:#0a0a0a;font-size:22px;text-decoration:none;\">\
<img src=\"https://forum.example.org/uploads/logo.png\" height=\"40\" style=\"clear:both;display:block;height:40px;margin:auto;max-width:100%;outline:0;\" alt=\"Example Forum\"></a></td><td></td></tr></table>\
<table border=\"0\" cellspacing=\"0\" width=\"100%\"><tr><td>\
<table width=\"100%\" class=\"body digest-content\" style=\"background:#f3f3f3;padding:0;border-spacing:0;font-family:Arial,sans-serif;font-size:14px;font-weight:200;line-height:1.3;vertical-align:top;\"><tr>\
{spacer}<td width=\"650\" style=\"vertical-align:top;padding:0;font-family:Arial,sans-serif;\">\
<table align=\"center\" class=\"digest-content-header with-accent-colors\" style=\"border-spacing:0;margin:0;padding:0;vertical-align:top;width:100%;{ACCENT}\"><tbody><tr>\
<td style=\"border-collapse:collapse!important;line-height:1.3;margin:0;padding:0;vertical-align:top;word-wrap:normal\"><br/>\
<center class=\"header-since-last-visit with-accent-colors\" style=\"font-size:22px;font-weight:400;line-height:36px;{ACCENT}\">Since your last visit</center>\
<table class=\"header-stats\" style=\"table-layout:fixed;margin:10px 0 20px 0;padding:0;vertical-align:top;width:100%;min-width:100%;\"><tbody>\
<tr class=\"header-stat-count\"><td style=\"text-align:center;font-size:36px;font-weight:400;\"><a class=\"with-accent-colors\" style=\"{ACCENT}\" href=\"https://forum.example.org/latest\"><strong>28</strong></a></td>\
<td style=\"text-align:center;font-size:36px;font-weight:400;\"><a class=\"with-accent-colors\" style=\"{ACCENT}\" href=\"https://forum.example.org/u\"><strong>75</strong></a></td></tr>\
<tr class=\"header-stat-description\"><td style=\"font-size:14px;font-weight:400;text-align:center;\"><a class=\"with-accent-colors\" style=\"{ACCENT}\" href=\"https://forum.example.org/latest\"><strong>New Topics</strong></a></td>\
<td style=\"font-size:14px;font-weight:400;text-align:center;\"><a class=\"with-accent-colors\" style=\"{ACCENT}\" href=\"https://forum.example.org/u\"><strong>New Users</strong></a></td></tr></tbody></table>\
<center class=\"header-popular-topics with-accent-colors\" style=\"font-size:22px;font-weight:400;margin-bottom: 8px;line-height:36px;{ACCENT}\">Popular Topics</center>\
</td></tr></tbody></table>{}{}\
<table class=\"digest-footer\" style=\"width:100%\"><tr><td align=\"center\" style=\"padding:16px 0 32px;color:#8f8f8f;font-size:12px\">You get this summary because you have not visited in a while. \
<a href=\"https://forum.example.org/my/preferences/emails\" style=\"color:#8f8f8f\">Unsubscribe</a></td></tr></table>\
</td>{spacer}</tr></table></td><td></td></tr></table></div>\
<img src=\"https://forum.example.org/email/open/abc.gif\" width=\"1\" height=\"1\" alt=\"\"></body></html>",
        topic(
            "Development",
            "0088cc",
            "December 20",
            "Flakes in the graphical installer",
            "faukah",
            "The installer could offer a flake-based configuration from the start. I tried a first version and it works on both UEFI and BIOS machines.",
            43,
            2
        ),
        topic(
            "Announcements",
            "e45735",
            "December 21",
            "Lix 2.94 is out",
            "lunaria",
            "This release brings faster evaluation, a new REPL and many fixes. Thanks to everyone who tested the release candidates.",
            61,
            14
        ),
    )
}

pub const NOTIFICATION_TEXT: &str =
    "ada commented on #4211: the installer loses the disk on the second try.";

/// A tracker's notification, built like GitHub's and forum reply mails
/// (made-up tracker and text): a fixed 600 px card that is also 100 %
/// wide, a header row of an avatar column 40 px wide beside percentage
/// columns, a quote bar of 4 px beside a 100 % cell, a page table of
/// `height: 100%` (as many templates). Qt's rich text drew
/// this text in a column a few pixels wide (M15).
pub fn notification() -> String {
    let para = |t: &str| format!("<p style=\"margin:0 0 12px 0;line-height:1.5\">{t}</p>");
    format!(
        "<html><head><style>.muted{{color:#57606a;font-size:12px}} .card{{background:#ffffff;border:1px solid #d0d7de;border-radius:8px}}</style></head>\
<body style=\"margin:0;height:100%;background:#f6f8fa\"><table width=\"100%\" height=\"100%\" cellpadding=\"0\" cellspacing=\"0\" bgcolor=\"#f6f8fa\" style=\"height:100%\"><tr><td align=\"center\" style=\"padding:24px 12px\">\
<table class=\"card\" width=\"600\" cellpadding=\"0\" cellspacing=\"0\" style=\"width:100%;max-width:600px;text-align:left\">\
<tr><td style=\"padding:16px 20px;border-bottom:1px solid #d0d7de\"><table width=\"100%\" cellpadding=\"0\" cellspacing=\"0\"><tr>\
<td width=\"40\" valign=\"top\"><img src=\"https://avatars.tracker.example.org/u/ada.png\" width=\"32\" height=\"32\" alt=\"ada\" style=\"border-radius:16px\"></td>\
<td width=\"85%\" valign=\"top\" style=\"padding-left:12px;font-size:14px;color:#24292f\"><b>ada</b> commented on \
<a href=\"https://tracker.example.org/os/installer/issues/4211\" style=\"color:#0969da;text-decoration:none\">#4211 Installer loses the disk on the second try</a></td>\
<td width=\"15%\" valign=\"top\" align=\"right\" class=\"muted\" style=\"white-space:nowrap\">2 hours ago</td></tr></table></td></tr>\
<tr><td style=\"padding:16px 20px\"><table width=\"100%\" cellpadding=\"0\" cellspacing=\"0\"><tr>\
<td width=\"4\" style=\"background:#d0d7de\"></td><td width=\"100%\" style=\"padding:0 0 0 12px;font-size:14px;color:#24292f\">{}{}{}</td></tr></table>\
<p style=\"margin:16px 0 0 0\"><a href=\"https://tracker.example.org/os/installer/issues/4211#c7\" style=\"display:inline-block;background:#1f883d;color:#ffffff;padding:6px 14px;border-radius:6px;text-decoration:none;font-size:14px\">View it on the tracker</a></p></td></tr>\
<tr><td class=\"muted\" style=\"padding:12px 20px;border-top:1px solid #d0d7de\">You are receiving this because you were mentioned. \
Reply to this mail directly, <a href=\"https://tracker.example.org/os/installer/issues/4211\" style=\"color:#57606a\">view it on the tracker</a> or \
<a href=\"https://tracker.example.org/notifications/unsubscribe\" style=\"color:#57606a\">unsubscribe</a>.</td></tr>\
</table></td></tr></table></body></html>",
        para(
            "I can reproduce this on two machines: the first run of the installer finds the disk, but after going back to the partitioning step it is gone from the list until the installer restarts."
        ),
        para(
            "It looks like the device list is read once and cached; going back never refreshes it. A refresh when the step is shown again would fix it, and a button to rescan would help with USB disks that come up late."
        ),
        para("Logs from both runs are attached to the issue. Happy to test a build with a fix."),
    )
}
