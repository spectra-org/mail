//! What the window remembers (`prefs.json` in the state dir): the sidebar,
//! the spellcheck language a draft switched to, the senders whose remote content
//! is allowed, those shown as sent ("show original") and those whose
//! designed mail is recoloured to the theme, and those who keep theirs as
//! designed (M23).

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub version: u32,
    pub prefs: Map<String, Value>,
    pub remote: BTreeSet<String>,
    pub original: BTreeSet<String>,
    /// Senders whose designed mail is recoloured to the theme.
    pub adapted: BTreeSet<String>,
    /// Senders whose designed mail stays as designed on its paper (a press
    /// of `O` on an adapted one), whatever `[html] designed` says.
    pub card: BTreeSet<String>,
    #[serde(skip)]
    path: Option<PathBuf>,
}

/// Keys the window may set.
pub fn key_ok(k: &str) -> bool {
    matches!(
        k,
        "sidebar"
            | "list_width"
            | "reader_width"
            | "view"
            | "compose_width"
            | "compose_height"
            | "spellcheck"
    )
}

impl Prefs {
    pub fn load(path: Option<PathBuf>) -> Prefs {
        let mut p: Prefs = path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        // Keys no longer known (the old per-account `spellcheck:<account>`).
        p.prefs.retain(|k, _| key_ok(k));
        p.version = 1;
        p.path = path;
        p
    }

    pub fn save(&self) {
        let Some(path) = &self.path else { return };
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let write = || -> std::io::Result<()> {
            if let Some(d) = path.parent() {
                std::fs::create_dir_all(d)?;
            }
            let tmp = path.with_extension("json.tmp");
            let mut f = std::fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .mode(0o600)
                .open(&tmp)?;
            f.write_all(
                serde_json::to_string_pretty(self)
                    .unwrap_or_default()
                    .as_bytes(),
            )?;
            f.sync_all()?;
            std::fs::rename(&tmp, path)
        };
        if let Err(e) = write() {
            eprintln!("mail: prefs not saved ({})", e.kind());
        }
    }

    pub fn set(&mut self, key: &str, value: Value) -> Result<(), String> {
        if !key_ok(key) {
            return Err(format!("no setting {key:?}"));
        }
        if value.is_null() {
            self.prefs.remove(key);
        } else {
            self.prefs.insert(key.into(), value);
        }
        self.save();
        Ok(())
    }

    /// Whether a sender's designed mail is adapted to the theme: what the
    /// user chose for it (either way), else `[html] designed`.
    pub fn adapts(&self, sender: &str, default: bool) -> bool {
        let s = sender.trim().to_lowercase();
        if self.adapted.contains(&s) {
            true
        } else if self.card.contains(&s) {
            false
        } else {
            default
        }
    }

    /// `O` on a designed mail: remember adapted (`on`) or as designed.
    pub fn choose_adapt(&mut self, sender: &str, on: bool) {
        Self::toggle(&mut self.adapted, sender, on);
        Self::toggle(&mut self.card, sender, !on);
    }

    pub fn toggle(set: &mut BTreeSet<String>, sender: &str, on: bool) {
        let s = sender.trim().to_lowercase();
        if on {
            set.insert(s);
        } else {
            set.remove(&s);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kept_across_a_restart() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("prefs.json");
        let mut p = Prefs::load(Some(path.clone()));
        p.set("sidebar", "rail".into()).unwrap();
        p.set("spellcheck", "de_DE".into()).unwrap();
        assert!(p.set("../x", 1.into()).is_err());
        assert!(p.set("spellcheck:work", "de_DE".into()).is_err());
        Prefs::toggle(&mut p.remote, "News@Shop.example", true);
        p.save();
        let q = Prefs::load(Some(path));
        assert_eq!(q.prefs["sidebar"], "rail");
        assert_eq!(q.prefs["spellcheck"], "de_DE");
        assert!(q.remote.contains("news@shop.example"));
    }

    #[test]
    fn designed_mail_follows_the_default_until_a_sender_is_chosen() {
        let mut p = Prefs::default();
        assert!(p.adapts("a@x.example", true));
        assert!(!p.adapts("a@x.example", false));
        p.choose_adapt("A@x.example", false);
        assert!(!p.adapts("a@x.example", true), "O keeps the card");
        assert!(p.adapts("b@x.example", true));
        p.choose_adapt("a@x.example", true);
        assert!(
            p.adapts("a@x.example", false),
            "adapted stays whatever the default"
        );
        assert!(p.card.is_empty());
    }

    #[test]
    fn a_sender_remembered_as_adapted_before_stays_adapted() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("prefs.json");
        std::fs::write(&path, r#"{"version":1,"adapted":["old@x.example"]}"#).unwrap();
        let p = Prefs::load(Some(path));
        assert!(p.card.is_empty());
        assert!(p.adapts("old@x.example", false));
        assert!(p.adapts("old@x.example", true));
    }

    #[test]
    fn old_per_account_spellcheck_is_dropped() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("prefs.json");
        std::fs::write(
            &path,
            r#"{"version":1,"prefs":{"sidebar":"rail","spellcheck:work":"de_DE"}}"#,
        )
        .unwrap();
        let p = Prefs::load(Some(path));
        assert_eq!(p.prefs.len(), 1);
        assert_eq!(p.prefs["sidebar"], "rail");
    }
}
