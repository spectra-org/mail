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
            compose: cfg.compose.clone(),
            spell: super::spelling::state(
                &cfg.compose.spellcheck,
                prefs.prefs.get("spellcheck").and_then(|v| v.as_str()),
                &self.languages,
            ),
            contacts: self.contacts_card.load(Ordering::Relaxed),
        };
        self.state.send_if_modified(|old| {
            let changed = *old != s;
            *old = s;
            changed
        });
    }
}
