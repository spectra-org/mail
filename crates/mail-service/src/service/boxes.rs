//! Folders and labels made, renamed and deleted (M24 LM1): here at once,
//! to the server through the outbox. A delete waits out the undo window
//! like a move; undone, the next sync brings the box and its mail back.

use std::sync::Arc;

use super::Hub;
use crate::domain::draft::Op;
use crate::domain::mailbox::{
    BoxRules, LabelKind, Mailbox, editable, plan_create, plan_rename, separator, subtree,
};
use crate::ports::store::MailStore;

/// The account's rules and boxes.
fn account(hub: &Hub, name: &str) -> Result<(BoxRules, Vec<Mailbox>), String> {
    let live = hub.live(name).ok_or_else(|| format!("no account {name}"))?;
    let rules = crate::adapters::provider(&live.account.kind)
        .map(|p| p.rules())
        .unwrap_or_default();
    let boxes = hub.store.lock().unwrap().mailboxes(Some(name));
    Ok((rules, boxes))
}

/// A mailbox id (`<account>/<path>`) of its account's boxes.
fn find<'a>(boxes: &'a [Mailbox], account: &str, id: &str) -> Result<&'a Mailbox, String> {
    id.strip_prefix(&format!("{account}/"))
        .and_then(|p| boxes.iter().find(|b| b.path == p))
        .ok_or_else(|| format!("{account} has no {id:?}"))
}

fn account_of(id: &str) -> &str {
    id.split_once('/').map_or(id, |(a, _)| a)
}

fn wake(hub: &Hub, account: &str) {
    if let Some(l) = hub.live(account) {
        l.wake.notify_one();
    }
}

pub fn create(
    hub: &Arc<Hub>,
    account_name: &str,
    kind: &str,
    parent: &str,
    name: &str,
    label_ids: &[String],
) -> Result<(), String> {
    let (rules, boxes) = account(hub, account_name)?;
    let kind = match kind {
        "folder" => LabelKind::Folder,
        "tag" => LabelKind::Tag,
        k => return Err(format!("no kind {k:?}")),
    };
    let parent = match parent {
        "" => None,
        id => Some(find(&boxes, account_name, id)?),
    };
    let plan = plan_create(&rules, &boxes, kind, parent, name)?;
    let mut all = boxes.clone();
    all.push(Mailbox {
        account: account_name.into(),
        path: plan.path.clone(),
        name: plan.name,
        role: crate::domain::mailbox::Role::Custom,
        kind,
        selectable: true,
    });
    {
        let mut s = hub.store.lock().unwrap();
        s.put_mailboxes(account_name, &all);
        s.outbox_push(account_name, &Op::CreateBox { parts: plan.parts });
    }
    if kind == LabelKind::Tag && !label_ids.is_empty() {
        let ids = super::moves::expand(hub, label_ids.to_vec(), true);
        super::labels::label(hub, &ids, &format!("{account_name}/{}", plan.path), true)?;
    }
    wake(hub, account_name);
    hub.changed(vec![account_name.into()]);
    Ok(())
}

pub fn rename(hub: &Arc<Hub>, id: &str, name: &str, parent: Option<&str>) -> Result<(), String> {
    let acc = account_of(id);
    let (rules, boxes) = account(hub, acc)?;
    let b = find(&boxes, acc, id)?;
    let parent = match parent {
        None => None,
        Some("") => Some(None),
        Some(p) => Some(Some(find(&boxes, acc, p)?)),
    };
    let plan = plan_rename(&rules, &boxes, b, name, parent)?;
    {
        let mut s = hub.store.lock().unwrap();
        s.rename_mailbox(acc, &b.path, &plan.path, separator(&boxes), &plan.name);
        s.outbox_push(
            acc,
            &Op::RenameBox {
                from: b.path.clone(),
                parts: plan.parts,
            },
        );
    }
    wake(hub, acc);
    hub.changed(vec![acc.into()]);
    Ok(())
}

/// Gone here at once with what is below it; the server's delete waits the
/// undo window (`moves::undo`).
pub fn delete(hub: &Arc<Hub>, id: &str) -> Result<(), String> {
    let acc = account_of(id);
    let (_, boxes) = account(hub, acc)?;
    let b = find(&boxes, acc, id)?;
    editable(b)?;
    let gone: Vec<String> = subtree(&boxes, &b.path, separator(&boxes))
        .iter()
        .map(|x| x.path.clone())
        .collect();
    let keep: Vec<Mailbox> = boxes
        .iter()
        .filter(|x| !gone.contains(&x.path))
        .cloned()
        .collect();
    let due = super::moves::due(hub);
    let entry = {
        let mut s = hub.store.lock().unwrap();
        s.put_mailboxes(acc, &keep);
        s.outbox_hold(
            acc,
            &Op::DeleteBox {
                path: b.path.clone(),
            },
            due,
        )
    };
    super::moves::held_box(hub, acc, entry);
    hub.changed(vec![acc.into()]);
    Ok(())
}
