//! The compose window's spellcheck: which language, and the checker's
//! answers (`spectra-spell` does the checking; it knows no mail).

use spectra_mail_core::protocol::{ServerMsg, Spelling};

use super::Hub;

/// The language drafts use and what the switch offers: the one picked
/// last (the pref `spellcheck`), else the config's first, else the
/// system's; the config's languages first, then every installed one.
pub fn state(config: &[String], picked: Option<&str>, installed: &[String]) -> Spelling {
    let mut languages: Vec<String> = if config.is_empty() {
        system().into_iter().collect()
    } else {
        config.to_vec()
    };
    for l in installed {
        if !languages.contains(l) {
            languages.push(l.clone());
        }
    }
    let language = picked
        .filter(|p| languages.iter().any(|l| l == p))
        .map(String::from)
        .or_else(|| languages.first().cloned())
        .unwrap_or_default();
    Spelling {
        language,
        languages,
        installed: installed.to_vec(),
    }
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

pub fn spell(hub: &Hub, seq: u64, lang: &str, text: &str) -> Result<ServerMsg, String> {
    let bad = hub.spell.misspelled(lang, text)?;
    Ok(ServerMsg::Spelled { seq, bad })
}

pub fn suggest(hub: &Hub, seq: u64, lang: &str, word: &str) -> Result<ServerMsg, String> {
    let words = hub.spell.suggest(lang, word)?;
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
    fn the_picked_language_sticks_while_it_is_offered() {
        let installed = ["de_DE".to_string(), "en_US".to_string()];
        let cfg = ["en_GB".to_string(), "de_DE".to_string()];
        let s = state(&cfg, None, &installed);
        assert_eq!(s.language, "en_GB");
        assert_eq!(s.languages, ["en_GB", "de_DE", "en_US"]);
        assert_eq!(state(&cfg, Some("en_US"), &installed).language, "en_US");
        assert_eq!(state(&cfg, Some("fr_FR"), &installed).language, "en_GB");
    }
}
