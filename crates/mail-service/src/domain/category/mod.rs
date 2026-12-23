//! Inbox categories (M16): Primary, Social, Promotions, Newsletters,
//! Transactions, guessed once per mail from its header, for every
//! account. Proton has its own, but Bridge exposes none, so these are ours.

mod rules;

pub use rules::{Signals, classify};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Category {
    #[default]
    Primary,
    Social,
    Promotions,
    Newsletters,
    Transactions,
}

/// Every category in the tabs' order: (category, name, icon).
pub const ALL: [(Category, &str, &str); 5] = [
    (Category::Primary, "Primary", "inbox"),
    (Category::Social, "Social", "group"),
    (Category::Promotions, "Promotions", "sell"),
    (Category::Newsletters, "Newsletters", "newspaper"),
    (Category::Transactions, "Transactions", "receipt_long"),
];

impl Category {
    pub fn as_str(self) -> &'static str {
        match self {
            Category::Primary => "primary",
            Category::Social => "social",
            Category::Promotions => "promotions",
            Category::Newsletters => "newsletters",
            Category::Transactions => "transactions",
        }
    }

    pub fn parse(s: &str) -> Option<Category> {
        ALL.iter().map(|a| a.0).find(|c| c.as_str() == s)
    }
}

#[cfg(test)]
mod tests;
