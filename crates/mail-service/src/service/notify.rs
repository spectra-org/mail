//! New mail → one notification per account and mailbox sync (the newest
//! unread one, "and n more"), if the user wants them; and what the user
//! did with one.

use std::sync::Arc;

use spectra_mail_core::model::{Opened, Role};
use spectra_mail_core::protocol::ServerMsg;
use spectra_rt::sync::mpsc;

use super::accounts::Live;
use super::{Hub, convert, mail};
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
        buttons: hub.config().notifications.buttons,
    };
    eprintln!("mail: {}: {} new", live.name, fresh.len());
    let hub = hub.clone();
    // Runs until the notification closes (its actions come back here).
    drop(spectra_rt::spawn(async move {
        if let Some(a) = hub.notifier.notify(&n).await {
            let _ = hub.actions.send(a);
        }
    }));
}

/// A notification's buttons.
pub async fn actions(hub: Arc<Hub>, mut rx: mpsc::UnboundedReceiver<Action>) {
    while let Some(a) = rx.recv().await {
        match a {
            Action::Open(id) => {
                // The window opens that conversation (in the unified inbox).
                let open = convert::store_id(&id)
                    .and_then(|n| hub.store.lock().unwrap().message(n))
                    .map(|s| Opened {
                        account: s.envelope.account.clone(),
                        thread: s.thread.clone(),
                        id: id.clone(),
                    });
                hub.show(ServerMsg::Show {
                    view: "unified:inbox".into(),
                    compose: false,
                    to: Vec::new(),
                    group: String::new(),
                    open,
                });
                (hub.opener)();
            }
            Action::Read(id) => {
                let _ = mail::mark(&hub, &[id], Some(true), None);
            }
            Action::Archive(id) => {
                let _ = super::moves::move_to(&hub, &[id], "archive");
            }
        }
    }
}
