//! The rules: what a header says about a mail, first match wins (Social,
//! Transactions, Promotions, Newsletters, else Primary).

use super::Category;

/// What the parser read from a header, provider-free.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Signals {
    /// The sender's address.
    pub from: String,
    pub subject: String,
    /// `List-Id` or `List-Unsubscribe`.
    pub list: bool,
    /// A marketing sender's header (Mailchimp, SendGrid, Klaviyo, …).
    pub marketing: bool,
    /// A machine's mail: `Auto-Submitted`, a bulk `Precedence`, a no-reply sender.
    pub machine: bool,
}

/// Social networks' sending domains (and their subdomains).
const SOCIAL: [&str; 22] = [
    "facebookmail.com",
    "facebook.com",
    "instagram.com",
    "linkedin.com",
    "twitter.com",
    "x.com",
    "threads.net",
    "pinterest.com",
    "tiktok.com",
    "reddit.com",
    "redditmail.com",
    "discord.com",
    "snapchat.com",
    "tumblr.com",
    "youtube.com",
    "twitch.tv",
    "meetup.com",
    "nextdoor.com",
    "strava.com",
    "xing.com",
    "bsky.app",
    "quora.com",
];

/// Words of orders, receipts, invoices, bookings, shipping and payments.
const TRANSACTION: [&str; 30] = [
    "order",
    "receipt",
    "invoice",
    "payment",
    "paid",
    "purchase",
    "shipped",
    "shipping",
    "delivery",
    "booking",
    "reservation",
    "confirmation",
    "your ticket",
    "refund",
    "subscription renew",
    "bestellung",
    "rechnung",
    "quittung",
    "zahlung",
    "bezahlt",
    "kauf",
    "versand",
    "versendet",
    "lieferung",
    "buchung",
    "reservierung",
    "bestätigung",
    "rückerstattung",
    "ihr ticket",
    "kontoauszug",
];

/// Words of sales and offers.
const PROMOTION: [&str; 16] = [
    "% off",
    "sale",
    "deal",
    "discount",
    "coupon",
    "offer",
    "free shipping",
    "black friday",
    "cyber monday",
    "rabatt",
    "angebot",
    "gutschein",
    "% auf",
    "sonderangebot",
    "aktion",
    "versandkostenfrei",
];

fn domain_is(addr: &str, list: &[&str]) -> bool {
    let d = addr.rsplit('@').next().unwrap_or_default().to_lowercase();
    list.iter()
        .any(|s| d == *s || d.ends_with(&format!(".{s}")))
}

/// A word list hit: whole words for the short ones, so "sale" is not in
/// "wholesale" and "order" not in "border"; a plural `s` and German
/// compounds after `-ung` (Rechnungsnummer) still count.
fn says(subject: &str, words: &[&str]) -> bool {
    let s = subject.to_lowercase();
    let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
    words.iter().any(|w| {
        s.match_indices(w).any(|(i, _)| {
            let before = s[..i].chars().next_back();
            let mut rest = s[i + w.len()..].chars();
            let after = rest.next();
            let ends = edge(after) || (after == Some('s') && edge(rest.next()));
            (w.starts_with('%') || edge(before)) && (ends || w.ends_with("ung"))
        })
    })
}

pub fn classify(s: &Signals) -> Category {
    if domain_is(&s.from, &SOCIAL) {
        return Category::Social;
    }
    if (s.machine || s.list) && says(&s.subject, &TRANSACTION) {
        return Category::Transactions;
    }
    if s.list && (s.marketing || says(&s.subject, &PROMOTION)) {
        return Category::Promotions;
    }
    if s.list {
        return Category::Newsletters;
    }
    Category::Primary
}
