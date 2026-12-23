//! Spellchecking for a text editor: which words of a text are misspelled
//! (as UTF-16 ranges), suggestions, a personal word list. Hunspell
//! dictionaries (`<lang>.aff` + `<lang>.dic`) through spellbook, loaded on
//! first use. Knows no app: the caller names the dirs and the word list.

mod dicts;
mod personal;
pub mod text;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub use dicts::{Dictionaries, search_path};
pub use personal::Personal;

/// The port: one language's dictionary.
pub trait Speller: Send + Sync {
    fn check(&self, word: &str) -> bool;
    fn suggest(&self, word: &str) -> Vec<String>;
    /// Accepts `word` from now on (the personal list).
    fn learn(&mut self, word: &str);
}

/// At most this many suggestions per word.
pub const SUGGESTIONS: usize = 5;

/// The dictionaries and the personal list together.
pub struct Checker {
    dicts: Mutex<Dictionaries>,
    personal: Mutex<Personal>,
}

impl Checker {
    /// `dirs`: where `<lang>.aff`/`.dic` are looked for, in order;
    /// `words`: the personal word list (one word a line).
    pub fn new(dirs: Vec<PathBuf>, words: Option<PathBuf>) -> Checker {
        Checker {
            dicts: Mutex::new(Dictionaries::new(dirs)),
            personal: Mutex::new(Personal::load(words)),
        }
    }

    /// The languages with a dictionary installed (`de_DE`, `en_US`, …).
    pub fn languages(&self) -> Vec<String> {
        self.dicts.lock().unwrap().languages()
    }

    fn speller(&self, lang: &str) -> Result<Arc<Mutex<dyn Speller>>, String> {
        let personal = self.personal.lock().unwrap();
        self.dicts.lock().unwrap().get(lang, personal.words())
    }

    /// The dictionaries of `langs` that load; an error only when none does.
    fn spellers(&self, langs: &[String]) -> Result<Vec<Arc<Mutex<dyn Speller>>>, String> {
        let mut out = Vec::new();
        let mut err = None;
        for l in langs {
            match self.speller(l) {
                Ok(s) => out.push(s),
                Err(e) => err = err.or(Some(e)),
            }
        }
        if out.is_empty() {
            return Err(err.unwrap_or_else(|| "no language".into()));
        }
        Ok(out)
    }

    /// The misspelled words of `text`: `[start, end)` in UTF-16 units. A
    /// word is fine when any of the `langs` accepts it.
    pub fn misspelled(&self, langs: &[String], text: &str) -> Result<Vec<[u32; 2]>, String> {
        let spellers = self.spellers(langs)?;
        let guards: Vec<_> = spellers.iter().map(|s| s.lock().unwrap()).collect();
        Ok(text::words(text)
            .into_iter()
            .filter(|w| !guards.iter().any(|s| s.check(w.text)))
            .map(|w| [w.start, w.end])
            .collect())
    }

    /// Suggestions of every language, best first: the languages take turns
    /// (each one's first, then each one's second, ...), duplicates once.
    pub fn suggest(&self, langs: &[String], word: &str) -> Result<Vec<String>, String> {
        let lists: Vec<Vec<String>> = self
            .spellers(langs)?
            .iter()
            .map(|s| s.lock().unwrap().suggest(word.trim()))
            .collect();
        let mut out: Vec<String> = Vec::new();
        for i in 0..lists.iter().map(Vec::len).max().unwrap_or(0) {
            for w in lists.iter().filter_map(|l| l.get(i)) {
                if !out.contains(w) {
                    out.push(w.clone());
                }
            }
        }
        out.truncate(SUGGESTIONS);
        Ok(out)
    }

    /// Adds `word` to the personal list (kept) and every loaded dictionary.
    pub fn learn(&self, word: &str) -> Result<(), String> {
        let word = word.trim();
        if word.is_empty() || word.chars().any(|c| c.is_whitespace() || c == '/') {
            return Err("not a word".into());
        }
        self.personal.lock().unwrap().add(word)?;
        self.dicts.lock().unwrap().learn(word);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
