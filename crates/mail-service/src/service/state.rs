//! The state every client gets: accounts and their counts, remembered
//! settings, the config's look. Counts only, never a subject or sender.

use std::sync::atomic::Ordering;

use spectra_mail_core::model::AccountInfo;
use spectra_mail_core::protocol::State;

use super::Hub;
use crate::ports::store::MailStore;

impl Hub {
    pub fn recount(&self) {
        let cfg = self.config();
        let prefs = self.prefs.lock().unwrap();
        let store = self.store.lock().unwrap();
        let accounts: Vec<AccountInfo> = self
            .accounts
            .lock()
            .unwrap()
            .iter()
            .map(|l| {
                let a = &l.account;
                let (status, error) = l.status();
                AccountInfo {
                    name: a.name.clone(),
                    kind: a.kind.clone(),
                    address: a.address.clone(),
                    identities: a.identities.clone(),
                    display_name: a.display_name.clone(),
                    colour: a.colour.clone(),
                    status,
                    error,
                    managed: a.managed,
                    unread: store.unread(&a.name),
                    pending: store.outbox(&a.name).len() as u32,
                    signature: a.signature.clone(),
                    auth: if l.secret.external() {
                        "file"
                    } else {
                        "password"
                    }
                    .into(),
                    login: if status == spectra_mail_core::model::Status::SignIn {
                        "needed".into()
                    } else {
                        String::new()
                    },
                    host: a
                        .config
                        .imap
                        .as_ref()
                        .map(|s| s.host.clone())
                        .unwrap_or_else(|| {
                            if a.kind == "proton" {
                                "127.0.0.1".into()
                            } else {
                                String::new()
                            }
                        }),
                }
            })
            .collect();
        let s = State {
            unread: accounts.iter().map(|a| a.unread).sum(),
            accounts,
            sharing: self.sharing.load(Ordering::Relaxed),
            prefs: prefs.prefs.clone(),
            window: cfg.window.clone(),
            html: cfg.html.clone(),
            views: cfg.views.clone(),
            keys: cfg.keys.clone(),
            compose: spectra_mail_core::config::Compose {
                spellcheck: spellcheck(&cfg.compose.spellcheck),
                ..cfg.compose.clone()
            },
        };
        self.state.send_if_modified(|old| {
            let changed = *old != s;
            *old = s;
            changed
        });
    }
}

/// The config's spellcheck languages, else the system's (`LC_ALL`,
/// `LC_MESSAGES`, `LANG`: `de_DE.UTF-8` gives `de_DE`).
fn spellcheck(config: &[String]) -> Vec<String> {
    if !config.is_empty() {
        return config.to_vec();
    }
    let env = |k| std::env::var(k).ok().filter(|v: &String| !v.is_empty());
    let lang = env("LC_ALL")
        .or_else(|| env("LC_MESSAGES"))
        .or_else(|| env("LANG"))
        .and_then(|v| locale_lang(&v));
    lang.into_iter().collect()
}

fn locale_lang(locale: &str) -> Option<String> {
    let l = locale.split(['.', '@']).next().unwrap_or_default();
    (!l.is_empty() && l != "C" && l != "POSIX").then(|| l.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_language_from_the_locale() {
        assert_eq!(locale_lang("de_DE.UTF-8").as_deref(), Some("de_DE"));
        assert_eq!(locale_lang("sr_RS@latin").as_deref(), Some("sr_RS"));
        assert_eq!(locale_lang("C.UTF-8"), None);
        assert_eq!(spellcheck(&["en_GB".into()]), ["en_GB"]);
    }
}
