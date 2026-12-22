//! Groups of Contacts in a mail (C1, CG3): each group is sent as its
//! members, less the people dropped for this mail, to Bcc or to the field
//! it was put in.

use std::collections::{HashMap, HashSet};

use spectra_mail_core::model::Draft;

use super::split_addr;

fn key(s: &str) -> String {
    split_addr(s).1.to_lowercase()
}

/// The draft with its groups put into To, Cc and Bcc. `now` holds the
/// members Contacts gave at send time, by group id; a group it did not
/// answer for goes to the members it had when it was picked. An address
/// already in the mail is not added again.
pub fn resolve(d: &Draft, now: &HashMap<String, Vec<String>>) -> Draft {
    let mut out = d.clone();
    out.groups.clear();
    let mut seen: HashSet<String> =
        d.to.iter()
            .chain(&d.cc)
            .chain(&d.bcc)
            .map(|a| key(a))
            .collect();
    for g in &d.groups {
        let dropped: HashSet<String> = g.dropped.iter().map(|a| key(a)).collect();
        let members = now.get(&g.id).unwrap_or(&g.members);
        let field = match (g.bcc, g.field.as_str()) {
            (true, _) | (false, "bcc") => &mut out.bcc,
            (false, "cc") => &mut out.cc,
            _ => &mut out.to,
        };
        for m in members {
            let k = key(m);
            if k.is_empty() || dropped.contains(&k) || !seen.insert(k) {
                continue;
            }
            field.push(m.clone());
        }
    }
    out
}

/// Every recipient's address, for Contacts' `used`.
pub fn recipients(d: &Draft) -> Vec<String> {
    d.to.iter()
        .chain(&d.cc)
        .chain(&d.bcc)
        .map(|a| split_addr(a).1)
        .filter(|a| !a.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use spectra_mail_core::recipients::GroupRecipient;

    fn family(bcc: bool, field: &str) -> GroupRecipient {
        GroupRecipient {
            id: "cat:me/contacts:Family".into(),
            name: "Family".into(),
            field: field.into(),
            bcc,
            members: vec![
                "Ana Weiss <ana@example.org>".into(),
                "Clara Ortiz <clara@example.net>".into(),
                "Maya Lindqvist <maya@example.net>".into(),
            ],
            dropped: vec!["clara@example.net".into()],
        }
    }

    fn draft(g: GroupRecipient) -> Draft {
        Draft {
            to: vec!["boss@example.com".into()],
            groups: vec![g],
            ..Default::default()
        }
    }

    #[test]
    fn a_group_goes_to_bcc_less_the_dropped() {
        let d = resolve(&draft(family(true, "to")), &HashMap::new());
        assert_eq!(d.to, vec!["boss@example.com"]);
        assert_eq!(
            d.bcc,
            vec![
                "Ana Weiss <ana@example.org>",
                "Maya Lindqvist <maya@example.net>"
            ]
        );
        assert!(d.groups.is_empty());
    }

    #[test]
    fn without_bcc_it_stays_where_it_was_put() {
        let d = resolve(&draft(family(false, "cc")), &HashMap::new());
        assert_eq!(d.cc.len(), 2);
        assert!(d.bcc.is_empty());
        let d = resolve(&draft(family(false, "to")), &HashMap::new());
        assert_eq!(d.to.len(), 3);
    }

    #[test]
    fn the_members_now_win_and_nobody_gets_it_twice() {
        let mut g = draft(family(true, "to"));
        g.to.push("ANA@example.org".into());
        let now = HashMap::from([(
            "cat:me/contacts:Family".to_string(),
            vec![
                "Ana Weiss <ana@example.org>".to_string(),
                "Clara Ortiz <clara@example.net>".to_string(),
                "Ben Okafor <ben@example.com>".to_string(),
            ],
        )]);
        let d = resolve(&g, &now);
        assert_eq!(d.bcc, vec!["Ben Okafor <ben@example.com>"]);
    }

    #[test]
    fn recipients_are_bare_addresses() {
        let d = resolve(&draft(family(true, "to")), &HashMap::new());
        assert_eq!(
            recipients(&d),
            vec!["boss@example.com", "ana@example.org", "maya@example.net"]
        );
    }
}
