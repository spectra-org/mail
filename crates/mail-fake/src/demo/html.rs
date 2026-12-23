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
