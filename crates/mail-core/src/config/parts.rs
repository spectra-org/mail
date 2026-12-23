//! The config's smaller tables.

use serde::{Deserialize, Serialize};

/// `[sync]`: how the service keeps the local cache.
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Sync {
    /// Bodies of mail from the last this many days are fetched and kept
    /// (search finds their text); older ones are fetched when opened.
    #[schemars(range(min = 1, max = 3650))]
    pub bodies_days: u32,
    /// Mailboxes other than the inbox are looked at this often (minutes);
    /// the inbox is pushed (IMAP IDLE) where the server offers it.
    #[schemars(range(min = 1, max = 1440))]
    pub poll_minutes: u32,
}

impl Default for Sync {
    fn default() -> Self {
        Self {
            bodies_days: 90,
            poll_minutes: 5,
        }
    }
}

/// `[notifications]`: a notification per new mail, with its sender and
/// subject, through the desktop's notification server (Spectra's daemon
/// holds them while a screen is shared).
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Notifications {
    pub enable: bool,
    /// Which mailboxes notify, by role (`inbox`) or name.
    pub mailboxes: Vec<String>,
    /// Mark read and Archive buttons on a notification. Off: only its click,
    /// which opens the mail (some notification servers, e.g. Caelestia's,
    /// open on a click only when a notification has no buttons).
    pub buttons: bool,
    /// Which of Proton's categories notify (new Inbox mail of an account
    /// whose Bridge serves them, M24); Proton's default: Primary only.
    pub categories: Vec<crate::config::Category>,
}

impl Default for Notifications {
    fn default() -> Self {
        Self {
            enable: true,
            mailboxes: vec!["inbox".into()],
            buttons: true,
            categories: vec![crate::config::Category::Primary],
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Sidebar {
    /// The tree (MA1).
    Open,
    /// The icon rail (MW2's).
    Rail,
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Decorations {
    /// The window's own minimize, maximize and close in its header on a
    /// floating desktop (KDE, GNOME) and nothing on a tiling one
    /// (Hyprland, sway, niri, river).
    Auto,
    /// Always the window's own buttons (no desktop title bar).
    App,
    /// The desktop's title bar.
    System,
    /// Neither (the header still moves the window, the edges resize).
    None,
}

/// `[window]`: the Mail window.
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Window {
    /// How the sidebar starts the first time; after that the window keeps
    /// what you left it at (`b`).
    pub sidebar: Sidebar,
    /// Below this window width (px) the sidebar starts as the rail.
    #[schemars(range(min = 400, max = 4000))]
    pub rail_below: u32,
    /// The title bar and buttons of the Mail and compose windows.
    pub decorations: Decorations,
}

impl Default for Window {
    fn default() -> Self {
        Self {
            sidebar: Sidebar::Open,
            rail_below: 1100,
            decorations: Decorations::Auto,
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HtmlLook {
    /// Themed like the shell: light mail darkened in a dark theme, hues kept.
    Adapted,
    /// As sent (a white page in a dark window).
    Original,
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DesignedLook {
    /// Recoloured to the theme with its backgrounds, every text readable.
    Adapted,
    /// Shown as its sender designed it, on its paper (a card in the pane).
    Card,
}

/// `[html]`: HTML mail (M9).
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Html {
    /// `O` on a mail shows the other look, remembered per sender.
    pub look: HtmlLook,
    /// A mail with backgrounds of its own (a newsletter): `adapted` to the
    /// theme, or shown as designed on its paper (`card`). `O` on a mail
    /// shows the other, remembered per sender (M23).
    pub designed: DesignedLook,
    /// In a dark theme, dim images a little.
    pub dim_images: bool,
}

impl Default for Html {
    fn default() -> Self {
        Self {
            look: HtmlLook::Adapted,
            designed: DesignedLook::Adapted,
            dim_images: false,
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Bridge {
    /// Use a Bridge that runs; never start one.
    Find,
    /// Start `protonmail-bridge --grpc --no-window` when none runs (Mail signs
    /// in through it, M12), stop it on quit (never a second one beside a
    /// running Bridge).
    Run,
}

/// `[proton]`: Proton Mail through Proton Mail Bridge (M3).
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Proton {
    pub bridge: Bridge,
    /// Bridge's IMAP port on 127.0.0.1.
    pub imap_port: u16,
    /// Bridge's SMTP port on 127.0.0.1.
    pub smtp_port: u16,
    /// Bridge's exported certificate (PEM), the only one trusted for it;
    /// empty: Bridge's own file in its config dir.
    pub cert: String,
    /// The Bridge command for `bridge = "run"`.
    pub command: String,
    /// Bridge's settings folder (its control file `grpcServerConfig.json`);
    /// empty: `~/.config/protonmail/bridge-v3`.
    pub settings: String,
    /// Proton's categories (M24): Mail starts Bridge with them shown
    /// (`PROTON_BRIDGE_CATEGORIES=1`, Mail's patched Bridge only) and offers
    /// the category tabs. Off: Bridge as Proton ships it.
    pub categories: bool,
}

impl Default for Proton {
    fn default() -> Self {
        Self {
            bridge: Bridge::Run,
            imap_port: 1143,
            smtp_port: 1025,
            cert: String::new(),
            command: "protonmail-bridge".into(),
            settings: String::new(),
            categories: false,
        }
    }
}

/// `[discover]`: how Add account finds a provider's settings.
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Discover {
    /// Ask Thunderbird's database (autoconfig.thunderbird.net) about the
    /// address's domain (only the domain is sent).
    pub ispdb: bool,
}

impl Default for Discover {
    fn default() -> Self {
        Self { ispdb: true }
    }
}

/// `[compose]`: writing mail.
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Compose {
    /// A group of Contacts goes to Bcc wherever it is typed (its members
    /// don't see each other); false: where it is typed. Each mail can
    /// change it in the group's menu.
    pub group_bcc: bool,
    /// The spellcheck languages of every draft (`en_GB`), or a list
    /// (`["de_DE", "en_US"]`), all checked at once: a word is fine when any
    /// of them accepts it. Empty: the system's.
    /// One for all accounts.
    #[serde(deserialize_with = "one_or_many")]
    pub spellcheck: Vec<String>,
}

impl Default for Compose {
    fn default() -> Self {
        Self {
            group_bcc: true,
            spellcheck: Vec::new(),
        }
    }
}

/// `"en_GB"` or `["de_DE", "en_US"]`.
fn one_or_many<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMany {
        One(String),
        Many(Vec<String>),
    }
    let all = match OneOrMany::deserialize(d)? {
        OneOrMany::One(s) => vec![s],
        OneOrMany::Many(v) => v,
    };
    Ok(all
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect())
}

/// `[[views]]`: a smart view.
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Default, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct View {
    pub name: String,
    pub query: String,
}
