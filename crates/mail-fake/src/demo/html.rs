//! The demo's HTML mail, each with its plain part: what real senders do
//! (table layout, inline styles, remote images, a pixel, a dark design).

pub const NEWS_TEXT: &str =
    "This week at Harbour Cinema: three new films, and the late show is back on Fridays.";

pub fn news() -> String {
    "<html><head><style>body{margin:0} .btn{background:#1a73e8;color:#ffffff}</style></head>\
<body style=\"background:#f4f1ea\"><table width=\"100%\" bgcolor=\"#f4f1ea\"><tr><td align=\"center\">\
<table width=\"600\" style=\"background-color:#ffffff;color:#222222;font-family:Georgia,serif\">\
<tr><td style=\"padding:24px\"><img src=\"https://cdn.harbourcinema.example.org/logo.png\" width=\"120\" height=\"40\" alt=\"Harbour Cinema\">\
<h1 style=\"color:#8a1c1c\">This week at the cinema</h1>\
<img src=\"https://cdn.harbourcinema.example.org/poster-week.jpg\" width=\"552\" height=\"240\" alt=\"This week's films\">\
<p>Three new films this week, and the late show is back on Fridays.</p>\
<table width=\"100%\"><tr><td><b>The Lighthouse Keeper</b><br>Thu 19:00, Fri 21:30</td>\
<td><b>Salt and Stone</b><br>Fri 18:00, Sat 20:00</td></tr></table>\
<p><a class=\"btn\" href=\"https://harbourcinema.example.org/week\" style=\"padding:8px 16px;border-radius:4px\">See the programme</a></p>\
<p style=\"color:#666666;font-size:12px\">You get this because you joined the newsletter. <a href=\"https://harbourcinema.example.org/unsubscribe\">Unsubscribe</a></p>\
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
