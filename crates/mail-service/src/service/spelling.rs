//! The compose window's spellcheck: which languages, and the checker's
//! answers (`spectra-spell` does the checking; it knows no mail).

use spectra_mail_core::protocol::{ServerMsg, Spelling};

use super::Hub;

/// The languages checked together: the config's, else the system's.
pub fn languages(config: &[String]) -> Vec<String> {
    if config.is_empty() {
        system().into_iter().collect()
    } else {
        config.to_vec()
    }
}

pub fn state(config: &[String], installed: &[String]) -> Spelling {
    Spelling {
        languages: languages(config),
        installed: installed.to_vec(),
    }
}

/// The configured languages that have a dictionary.
fn active(hub: &Hub) -> Vec<String> {
    let mut l = languages(&hub.config().compose.spellcheck);
    l.retain(|l| hub.languages.contains(l));
    l
}

/// The system's language (`LC_ALL`, `LC_MESSAGES`, `LANG`).
fn system() -> Option<String> {
    let env = |k| std::env::var(k).ok().filter(|v: &String| !v.is_empty());
    env("LC_ALL")
        .or_else(|| env("LC_MESSAGES"))
        .or_else(|| env("LANG"))
        .and_then(|v| locale_lang(&v))
}

/// `de_DE.UTF-8` gives `de_DE`; `C` and `POSIX` none.
fn locale_lang(locale: &str) -> Option<String> {
    let l = locale.split(['.', '@']).next().unwrap_or_default();
    (!l.is_empty() && l != "C" && l != "POSIX").then(|| l.to_string())
}

pub fn spell(hub: &Hub, seq: u64, text: &str) -> Result<ServerMsg, String> {
    let bad = hub.spell.misspelled(&active(hub), text)?;
    Ok(ServerMsg::Spelled { seq, bad })
}

pub fn suggest(hub: &Hub, seq: u64, word: &str) -> Result<ServerMsg, String> {
    let words = hub.spell.suggest(&active(hub), word)?;
    Ok(ServerMsg::Suggestions { seq, words })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_language_from_the_locale() {
        assert_eq!(locale_lang("de_DE.UTF-8").as_deref(), Some("de_DE"));
        assert_eq!(locale_lang("sr_RS@latin").as_deref(), Some("sr_RS"));
        assert_eq!(locale_lang("C.UTF-8"), None);
    }

    #[test]
    fn every_configured_language_is_used() {
        let cfg = ["en_GB".to_string(), "de_DE".to_string()];
        let installed = ["de_DE".to_string(), "en_US".to_string()];
        let s = state(&cfg, &installed);
        assert_eq!(s.languages, ["en_GB", "de_DE"]);
        assert_eq!(s.installed, ["de_DE", "en_US"]);
    }
}
