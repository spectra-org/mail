//! Labels' colours and Proton's categories (M24): looks and behaviour only.

use serde::{Deserialize, Serialize};

/// `[labels]`: how labels look (Bridge carries no colours).
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Default, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Labels {
    /// A label's name to a theme colour role (`Receipts = "peach"`); the
    /// others keep Mail's own colour for their name.
    pub colours: std::collections::BTreeMap<String, String>,
}

/// One of Proton's six categories.
#[derive(
    Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Primary,
    Social,
    Promotions,
    Newsletters,
    Transactions,
    Updates,
}

impl Category {
    /// Proton's order of the tabs.
    pub const ALL: [Category; 6] = [
        Category::Primary,
        Category::Social,
        Category::Promotions,
        Category::Newsletters,
        Category::Transactions,
        Category::Updates,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Category::Primary => "primary",
            Category::Social => "social",
            Category::Promotions => "promotions",
            Category::Newsletters => "newsletters",
            Category::Transactions => "transactions",
            Category::Updates => "updates",
        }
    }

    pub fn parse(s: &str) -> Option<Category> {
        Category::ALL
            .into_iter()
            .find(|c| c.as_str().eq_ignore_ascii_case(s))
    }
}

/// `[proton.categories]`: Proton's categories (M24). Mail's Bridge serves
/// them; the tabs show by themselves over a Proton Inbox and the unified
/// Inbox once Bridge does. The defaults are Proton's own.
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Categories {
    /// Off: Mail starts its Bridge without them and shows no tabs.
    pub enable: bool,
    /// The tabs, in Proton's order whatever the order here; Primary always.
    /// A hidden category's mail shows under Primary, as in Proton.
    pub show: Vec<Category>,
    /// Unread counts on the tabs; off: a dot for mail new since you last
    /// looked (Proton's defaults).
    pub counts: bool,
    /// Which categories notify new Inbox mail (Proton's default: Primary;
    /// Forums counts as Primary).
    pub notify: Vec<Category>,
}

impl Default for Categories {
    fn default() -> Self {
        Self {
            enable: true,
            show: vec![
                Category::Primary,
                Category::Social,
                Category::Promotions,
                Category::Newsletters,
            ],
            counts: false,
            notify: vec![Category::Primary],
        }
    }
}

impl Categories {
    /// The tabs shown, Primary first, in Proton's order.
    pub fn tabs(&self) -> Vec<Category> {
        Category::ALL
            .into_iter()
            .filter(|c| *c == Category::Primary || self.show.contains(c))
            .collect()
    }
}
