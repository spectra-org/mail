//! An account as the domain sees it: who it is and where it sends from.
//! How it is reached (servers, Bridge) is its provider adapter's business.

use spectra_mail_core::config::AccountConfig;

/// The theme roles handed out in order to accounts without a colour.
pub const COLOURS: [&str; 7] = ["mauve", "teal", "peach", "blue", "green", "pink", "yellow"];

#[derive(Clone, Debug, PartialEq)]
pub struct Account {
    pub name: String,
    pub kind: String,
    pub address: String,
    pub display_name: String,
    /// The address first, then the aliases.
    pub identities: Vec<String>,
    pub colour: String,
    pub signature: String,
    pub spellcheck: String,
    pub notify: Option<bool>,
    /// The settings its provider reads.
    pub config: AccountConfig,
    pub managed: bool,
}

impl Account {
    /// From its settings; `index` picks the colour when none is set.
    pub fn from_config(c: &AccountConfig, index: usize, managed: bool) -> Account {
        let mut identities = vec![c.address.clone()];
        for a in &c.aliases {
            if !identities.iter().any(|i| i.eq_ignore_ascii_case(a)) {
                identities.push(a.clone());
            }
        }
        Account {
            name: c.name.clone(),
            kind: if c.kind.is_empty() {
                "imap".into()
            } else {
                c.kind.clone()
            },
            address: c.address.clone(),
            display_name: c.display_name.clone().unwrap_or_default(),
            identities,
            colour: c
                .colour
                .clone()
                .filter(|c| !c.is_empty())
                .unwrap_or_else(|| COLOURS[index % COLOURS.len()].into()),
            signature: c.signature.clone().unwrap_or_default(),
            spellcheck: c.spellcheck.clone().unwrap_or_default(),
            notify: c.notify,
            config: c.clone(),
            managed,
        }
    }

    /// The identity a reply goes out from: the one the mail came to
    /// (any of `to` and `cc`), else the address.
    pub fn reply_identity<'a>(&'a self, recipients: &[String]) -> &'a str {
        self.identities
            .iter()
            .find(|i| recipients.iter().any(|r| r.eq_ignore_ascii_case(i)))
            .unwrap_or(&self.address)
    }

    pub fn owns(&self, address: &str) -> bool {
        self.identities
            .iter()
            .any(|i| i.eq_ignore_ascii_case(address))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identities_colours_and_replies() {
        let c = AccountConfig {
            name: "p".into(),
            kind: "proton".into(),
            address: "me@proton.example".into(),
            aliases: vec!["alias@proton.example".into(), "ME@proton.example".into()],
            ..Default::default()
        };
        let a = Account::from_config(&c, 1, false);
        assert_eq!(a.identities, ["me@proton.example", "alias@proton.example"]);
        assert_eq!(a.colour, "teal");
        assert_eq!(
            a.reply_identity(&["x@y".into(), "Alias@proton.example".into()]),
            "alias@proton.example"
        );
        assert_eq!(a.reply_identity(&["x@y".into()]), "me@proton.example");
        assert_eq!(
            Account::from_config(&AccountConfig::default(), 0, true).kind,
            "imap"
        );
    }
}
