//! Proton's categories (M24 CT2a): the inbox's tabs and a conversation
//! moved to another category. A category is a mailbox holding a copy of
//! each mail in it (Mail's patched Bridge); a move to one is Proton's
//! label call (a COPY), and the server drops the old category. Here the
//! old copies go at once, held for the undo window like a move.

use std::collections::BTreeMap;
use std::sync::Arc;

use spectra_mail_core::config::{Categories, Category};

use super::Hub;
use super::mail::{group, real};
use super::moves::{self, CatPart, Held};
use crate::domain::draft::Op;
use crate::domain::mailbox::{LabelKind, Role};
use crate::domain::search::Tab;
use crate::domain::view;
use crate::ports::store::MailStore;

/// The config's tabs by name (Primary first).
fn shown(c: &Categories) -> Vec<&'static str> {
    c.tabs().into_iter().map(Category::as_str).collect()
}

/// A query's `category:` as the tab shows it.
pub(super) fn resolve(hub: &Hub, t: Tab) -> Tab {
    t.resolve(&shown(&hub.config().proton.categories))
}

/// Unread conversations per shown tab of `view`.
pub fn tabs(hub: &Hub, id: &str) -> Result<BTreeMap<String, u32>, String> {
    let cfg = hub.config();
    let v = view::parse(id, &cfg.views).ok_or_else(|| format!("no view {id:?}"))?;
    let names = shown(&cfg.proton.categories);
    let tabs: Vec<(String, Tab)> = names
        .iter()
        .map(|n| (n.to_string(), Tab::Is(n.to_string()).resolve(&names)))
        .collect();
    Ok(hub
        .store
        .lock()
        .unwrap()
        .unread_tabs(&v, &tabs)
        .into_iter()
        .collect())
}

/// Each row's whole conversation (received mail only) to `category`.
pub fn categorize(hub: &Arc<Hub>, ids: Vec<String>, category: &str) -> Result<(), String> {
    let category = Category::parse(category)
        .ok_or_else(|| format!("no category {category:?}"))?
        .as_str();
    let ids = moves::expand(hub, ids, true);
    let due = moves::due(hub);
    let mut held = Held::default();
    let mut touched = Vec::new();
    let mut received = false;
    for ((account, mailbox), ms) in group(hub, &ids) {
        let mut s = hub.store.lock().unwrap();
        let boxes = s.mailboxes(Some(&account));
        if boxes
            .iter()
            .any(|b| b.path == mailbox && matches!(b.role, Role::Sent | Role::Drafts))
        {
            continue;
        }
        received = true;
        let Some(target) = boxes
            .iter()
            .find(|b| b.kind == LabelKind::Category && b.name.eq_ignore_ascii_case(category))
            .map(|b| b.path.clone())
        else {
            return Err(format!("{account} has no categories"));
        };
        let mut msgs = Vec::new();
        let mut message_ids = Vec::new();
        let mut uids = Vec::new();
        for (id, uid) in &ms {
            let Some(m) = s.message(*id) else { continue };
            let old = s.categories_of(&account, &m.envelope.message_id);
            if old == [target.clone()] {
                continue;
            }
            for o in old.iter().filter(|o| **o != target) {
                s.label_local(&[*id], o, false);
            }
            s.label_local(&[*id], &target, true);
            if real(*uid) {
                uids.push(*uid);
            }
            message_ids.push(m.envelope.message_id);
            msgs.push((*id, old));
        }
        if msgs.is_empty() {
            continue;
        }
        let entry = (!uids.is_empty()).then(|| {
            s.outbox_hold(
                &account,
                &Op::Label {
                    mailbox: mailbox.clone(),
                    uids,
                    tag: target.clone(),
                    on: true,
                    message_ids,
                },
                due,
            )
        });
        drop(s);
        held.cats.push(CatPart {
            account: account.clone(),
            target,
            entry,
            msgs,
        });
        moves::send_after(hub, &account);
        touched.push(account);
    }
    if !received {
        return Err("only received mail has a category".into());
    }
    *hub.last_move.lock().unwrap() = Some(held);
    hub.changed(touched);
    Ok(())
}
