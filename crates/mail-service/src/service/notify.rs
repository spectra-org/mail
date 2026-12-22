//! New mail → one notification per account and mailbox sync (the newest
//! unread one, "and n more"), if the user wants them; and what the user
//! did with one.

use std::sync::Arc;

use spectra_mail_core::model::Role;
use spectra_rt::sync::mpsc;

use super::accounts::Live;
use super::{Event, Hub, convert, mail};
use crate::ports::notify::{Action, NewMail};
use crate::ports::store::MailStore;

pub fn new_mail(hub: &Arc<Hub>, live: &Live, role: Role, ids: &[i64]) {
    let cfg = hub.config();
    let on = live.account.notify.unwrap_or(cfg.notifications.enable);
    if !on
        || !cfg
            .notifications
            .mailboxes
            .iter()
            .any(|m| m == role.as_str())
    {
        return;
    }
    let mut fresh: Vec<_> = {
        let s = hub.store.lock().unwrap();
        ids.iter()
            .filter_map(|i| s.message(*i))
            .filter(|m| !m.envelope.flags.seen)
            .collect()
    };
    if fresh.is_empty() {
        return;
    }
    fresh.sort_by_key(|m| std::cmp::Reverse(m.envelope.date));
    let newest = &fresh[0];
    let e = &newest.envelope;
    let n = NewMail {
        account: live.name.clone(),
        id: convert::wire_id(newest),
        from: if e.from.name.is_empty() {
            e.from.addr.clone()
        } else {
            e.from.name.clone()
        },
        subject: e.subject.clone(),
        more: fresh.len() as u32 - 1,
    };
    eprintln!("mail: {}: {} new", live.name, fresh.len());
    let hub = hub.clone();
    // Runs until the notification closes (its actions come back here).
    drop(spectra_rt::spawn(
        async move { hub.notifier.notify(&n).await },
    ));
}

/// A notification's buttons.
pub async fn actions(hub: Arc<Hub>, mut rx: mpsc::UnboundedReceiver<Action>) {
    while let Some(a) = rx.recv().await {
        match a {
            Action::Open(id) => {
                let view = id
                    .split_once(':')
                    .map(|_| "unified:inbox".to_string())
                    .unwrap_or_default();
                *hub.window.lock().unwrap() = Some((view.clone(), false));
                let _ = hub.events.send(Event::Show {
                    view,
                    compose: false,
                });
                crate::cli::app::open_window();
            }
            Action::Read(id) => {
                let _ = mail::mark(&hub, &[id], Some(true), None);
            }
            Action::Archive(id) => {
                let _ = mail::move_to(&hub, &[id], "archive");
            }
        }
    }
}
