//! The personal word list: one word a line, kept in the app's state.

use std::path::PathBuf;

#[derive(Default)]
pub struct Personal {
    words: Vec<String>,
    path: Option<PathBuf>,
}

impl Personal {
    pub fn load(path: Option<PathBuf>) -> Personal {
        let words = path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|t| {
                t.lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default();
        Personal { words, path }
    }

    pub fn words(&self) -> &[String] {
        &self.words
    }

    pub fn add(&mut self, word: &str) -> Result<(), String> {
        if self.words.iter().any(|w| w == word) {
            return Ok(());
        }
        self.words.push(word.to_string());
        self.save()
    }

    fn save(&self) -> Result<(), String> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let write = || -> std::io::Result<()> {
            if let Some(d) = path.parent() {
                std::fs::create_dir_all(d)?;
            }
            let tmp = path.with_extension("tmp");
            std::fs::write(&tmp, self.words.join("\n") + "\n")?;
            std::fs::rename(&tmp, path)
        };
        write().map_err(|e| format!("word list not saved ({})", e.kind()))
    }
}
