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
            .filter(|m| {
                role != Role::Inbox
                    || wanted(&*s, &cfg, &m.envelope.account, &m.envelope.message_id)
            })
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

/// Proton's categories (M24): inbox mail notifies only from the
/// `[proton.categories] notify`; a mail in none (plain IMAP) always.
fn wanted(
    s: &dyn MailStore,
    cfg: &spectra_mail_core::Config,
    account: &str,
    message_id: &str,
) -> bool {
    if !cfg.proton.categories.enable {
        return true;
    }
    let Some(c) = s.categories_of(account, message_id).into_iter().next() else {
        return true;
    };
    let name = s
        .mailboxes(Some(account))
        .into_iter()
        .find(|b| b.path == c)
        .map(|b| b.name.to_lowercase())
        .unwrap_or_default();
    // Each category notifies on its own (Proton's Notify), shown or not;
    // the legacy Forums is Primary's.
    let c = spectra_mail_core::config::Category::parse(&name)
        .unwrap_or(spectra_mail_core::config::Category::Primary);
    cfg.proton.categories.notify.contains(&c)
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
                    new: Default::default(),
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
