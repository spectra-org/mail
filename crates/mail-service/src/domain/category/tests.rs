use super::*;

fn sig(from: &str, subject: &str, list: bool, marketing: bool, machine: bool) -> Signals {
    Signals {
        from: from.into(),
        subject: subject.into(),
        list,
        marketing,
        machine,
    }
}

#[test]
fn people_stay_primary() {
    let c = classify(&sig(
        "maya@example.org",
        "Your order of pizza?",
        false,
        false,
        false,
    ));
    assert_eq!(c, Category::Primary);
}

#[test]
fn social_by_sender_domain() {
    let c = classify(&sig(
        "notification@facebookmail.com",
        "New post",
        true,
        false,
        true,
    ));
    assert_eq!(c, Category::Social);
    let c = classify(&sig("x@mail.linkedin.com", "Jobs", true, true, false));
    assert_eq!(c, Category::Social);
    // Not a lookalike.
    let c = classify(&sig("a@notx.com", "Hi", false, false, false));
    assert_eq!(c, Category::Primary);
}

#[test]
fn receipts_from_machines_are_transactions() {
    for subject in [
        "Your order 19980 has shipped",
        "Ihre Bestellung ist unterwegs",
        "Rechnung für Dezember",
        "Booking confirmation: Ferry",
    ] {
        let c = classify(&sig("shop@example.org", subject, false, false, true));
        assert_eq!(c, Category::Transactions, "{subject}");
    }
    // A person writing about an order is still a person.
    let c = classify(&sig("maya@example.org", "Your order", false, false, false));
    assert_eq!(c, Category::Primary);
    // Whole words: a border is no order.
    let c = classify(&sig(
        "news@example.org",
        "Across the border",
        true,
        false,
        false,
    ));
    assert_eq!(c, Category::Newsletters);
}

#[test]
fn lists_are_promotions_or_newsletters() {
    let c = classify(&sig("shop@example.org", "Weekly picks", true, true, false));
    assert_eq!(c, Category::Promotions);
    let c = classify(&sig(
        "shop@example.org",
        "30% off everything",
        true,
        false,
        false,
    ));
    assert_eq!(c, Category::Promotions);
    let c = classify(&sig(
        "shop@example.org",
        "Wholesale prices explained",
        true,
        false,
        false,
    ));
    assert_eq!(c, Category::Newsletters);
    let c = classify(&sig(
        "digest@example.org",
        "This week in Rust",
        true,
        false,
        false,
    ));
    assert_eq!(c, Category::Newsletters);
}

#[test]
fn ids_round_trip() {
    for (c, _, _) in ALL {
        assert_eq!(Category::parse(c.as_str()), Some(c));
    }
    assert_eq!(Category::parse("nope"), None);
}
