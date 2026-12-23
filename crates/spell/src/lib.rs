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

    /// The misspelled words of `text`: `[start, end)` in UTF-16 units.
    pub fn misspelled(&self, lang: &str, text: &str) -> Result<Vec<[u32; 2]>, String> {
        let s = self.speller(lang)?;
        let s = s.lock().unwrap();
        Ok(text::words(text)
            .into_iter()
            .filter(|w| !s.check(w.text))
            .map(|w| [w.start, w.end])
            .collect())
    }

    pub fn suggest(&self, lang: &str, word: &str) -> Result<Vec<String>, String> {
        let s = self.speller(lang)?;
        let mut out = s.lock().unwrap().suggest(word.trim());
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
