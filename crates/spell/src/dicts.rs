//! The Hunspell dictionaries found in a list of dirs, each loaded on first
//! use and kept; the spellbook adapter of the `Speller` port.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::Speller;

pub struct Dictionaries {
    dirs: Vec<PathBuf>,
    loaded: BTreeMap<String, Arc<Mutex<dyn Speller>>>,
}

impl Dictionaries {
    pub fn new(dirs: Vec<PathBuf>) -> Dictionaries {
        Dictionaries {
            dirs,
            loaded: BTreeMap::new(),
        }
    }

    pub fn languages(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .dirs
            .iter()
            .filter_map(|d| std::fs::read_dir(d).ok())
            .flatten()
            .filter_map(|e| {
                let p = e.ok()?.path();
                let lang = p.file_stem()?.to_str()?.to_string();
                (p.extension()? == "dic" && p.with_extension("aff").exists()).then_some(lang)
            })
            .filter(|l| valid(l))
            .collect();
        out.sort();
        out.dedup();
        out
    }

    /// The dictionary of `lang`, loaded with `personal` the first time.
    pub fn get(
        &mut self,
        lang: &str,
        personal: &[String],
    ) -> Result<Arc<Mutex<dyn Speller>>, String> {
        if !valid(lang) {
            return Err(format!("no language {lang:?}"));
        }
        if let Some(s) = self.loaded.get(lang) {
            return Ok(s.clone());
        }
        let (aff, dic) = self
            .dirs
            .iter()
            .find_map(|d| {
                let aff = std::fs::read(d.join(format!("{lang}.aff"))).ok()?;
                let dic = std::fs::read(d.join(format!("{lang}.dic"))).ok()?;
                Some((aff, dic))
            })
            .ok_or_else(|| format!("no dictionary for {lang}"))?;
        let (aff, dic) = utf8(&aff, &dic).map_err(|e| format!("dictionary {lang}: {e}"))?;
        let mut d = Spellbook(
            spellbook::Dictionary::new(&aff, &dic)
                .map_err(|e| format!("dictionary {lang}: {e}"))?,
        );
        for w in personal {
            d.learn(w);
        }
        let s: Arc<Mutex<dyn Speller>> = Arc::new(Mutex::new(d));
        self.loaded.insert(lang.to_string(), s.clone());
        Ok(s)
    }

    pub fn learn(&mut self, word: &str) {
        for s in self.loaded.values() {
            s.lock().unwrap().learn(word);
        }
    }
}

/// `de_DE`, `en`, `sr-Latn`: letters, digits, `_` and `-` only (a file name).
fn valid(lang: &str) -> bool {
    !lang.is_empty()
        && lang.len() <= 32
        && lang
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Both files as UTF-8: many dictionaries are ISO 8859-1 or -15 (their
/// `SET`); the `SET` line then says UTF-8.
fn utf8(aff: &[u8], dic: &[u8]) -> Result<(String, String), String> {
    let set = aff
        .split(|b| *b == b'\n')
        .find_map(|l| l.strip_prefix(b"SET "))
        .map(|s| String::from_utf8_lossy(s).trim().to_uppercase())
        .unwrap_or_else(|| "ISO8859-1".into());
    let decode = |b: &[u8]| -> Result<String, String> {
        match set.as_str() {
            "UTF-8" => String::from_utf8(b.to_vec()).map_err(|_| "not UTF-8".to_string()),
            "ISO8859-1" => Ok(b.iter().map(|&c| c as char).collect()),
            "ISO8859-15" => Ok(b.iter().map(|&c| latin9(c)).collect()),
            other => Err(format!("encoding {other} not supported")),
        }
    };
    let aff = decode(aff)?
        .lines()
        .map(|l| {
            if l.starts_with("SET ") {
                "SET UTF-8"
            } else {
                l
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    Ok((aff, decode(dic)?))
}

/// ISO 8859-15: Latin-1 with eight places changed (€, Š, š, Ž, ž, Œ, œ, Ÿ).
fn latin9(c: u8) -> char {
    match c {
        0xA4 => '€',
        0xA6 => 'Š',
        0xA8 => 'š',
        0xB4 => 'Ž',
        0xB8 => 'ž',
        0xBC => 'Œ',
        0xBD => 'œ',
        0xBE => 'Ÿ',
        c => c as char,
    }
}

struct Spellbook(spellbook::Dictionary);

impl Speller for Spellbook {
    fn check(&self, word: &str) -> bool {
        self.0.check(word)
    }

    fn suggest(&self, word: &str) -> Vec<String> {
        let mut out = Vec::new();
        self.0.suggest(word, &mut out);
        out
    }

    fn learn(&mut self, word: &str) {
        let _ = self.0.add(word);
    }
}

/// Where dictionaries usually are: the dirs in `env` (colon separated)
/// first, then `$XDG_DATA_HOME` and `$XDG_DATA_DIRS` (`hunspell/`,
/// `myspell/`), then `/usr/share/hunspell`.
pub fn search_path(env: &str) -> Vec<PathBuf> {
    let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let mut out: Vec<PathBuf> = var(env)
        .map(|v| v.split(':').map(PathBuf::from).collect())
        .unwrap_or_default();
    let mut data: Vec<PathBuf> = var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| var("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .into_iter()
        .collect();
    data.extend(
        var("XDG_DATA_DIRS")
            .unwrap_or_else(|| "/usr/local/share:/usr/share".into())
            .split(':')
            .map(PathBuf::from),
    );
    for d in data {
        out.push(d.join("hunspell"));
        out.push(d.join("myspell"));
    }
    out.push("/usr/share/hunspell".into());
    out.retain(|p| p.is_absolute());
    out.dedup();
    out
}
