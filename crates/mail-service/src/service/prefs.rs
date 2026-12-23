//! What the window remembers (`prefs.json` in the state dir): the sidebar,
//! each account's spellcheck language, the senders whose remote content
//! is allowed, those shown as sent ("show original") and those whose
//! designed mail is recoloured to the theme.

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
    #[serde(skip)]
    path: Option<PathBuf>,
}

/// Keys the window may set: a short name, `spellcheck:<account>`.
pub fn key_ok(k: &str) -> bool {
    matches!(
        k,
        "sidebar" | "list_width" | "reader_width" | "view" | "compose_width" | "compose_height"
    ) || k
        .strip_prefix("spellcheck:")
        .is_some_and(spectra_accounts::store::valid_name)
}

impl Prefs {
    pub fn load(path: Option<PathBuf>) -> Prefs {
        let mut p: Prefs = path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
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

    pub fn toggle(set: &mut BTreeSet<String>, sender: &str, on: bool) {
        let s = sender.trim().to_lowercase();
        if on {
            set.insert(s);
        } else {
            set.remove(&s);
        }
    }

    pub fn spellcheck(&self, account: &str) -> Option<String> {
        self.prefs
            .get(&format!("spellcheck:{account}"))
            .and_then(Value::as_str)
            .map(String::from)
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
        p.set("spellcheck:work", "de_DE".into()).unwrap();
        assert!(p.set("../x", 1.into()).is_err());
        Prefs::toggle(&mut p.remote, "News@Shop.example", true);
        p.save();
        let q = Prefs::load(Some(path));
        assert_eq!(q.prefs["sidebar"], "rail");
        assert_eq!(q.spellcheck("work").as_deref(), Some("de_DE"));
        assert!(q.remote.contains("news@shop.example"));
    }
}
