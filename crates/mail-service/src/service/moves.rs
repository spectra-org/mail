//! Moving mail: at once in the store, to the server only after the undo
//! window (`Hub::hold`), so an undo never reaches the server.

use std::sync::Arc;

use super::Hub;
use super::mail::{group, real};
use crate::domain::draft::Op;
use crate::domain::mailbox::Role;
use crate::ports::store::MailStore;

/// The last move, per account: its held outbox entry and where each
/// message (store id, uid) was.
#[derive(Debug, Default)]
pub struct Held {
    parts: Vec<Part>,
    /// Held box deletes (M24): (account, outbox entry).
    boxes: Vec<(String, i64)>,
    /// Held category moves (M24).
    pub(super) cats: Vec<CatPart>,
}

/// A category move in one account: each message with the category boxes
/// it was in.
#[derive(Debug)]
pub(super) struct CatPart {
    pub account: String,
    pub target: String,
    pub entry: Option<i64>,
    pub msgs: Vec<(i64, Vec<String>)>,
}

#[derive(Debug)]
struct Part {
    account: String,
    from: String,
    entry: Option<i64>,
    msgs: Vec<(i64, u32)>,
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// When a held change goes to the server (unix seconds).
pub(super) fn due(hub: &Hub) -> i64 {
    now() + hub.hold.as_secs_f64().ceil() as i64
}

/// Wakes the account's worker once the undo window has passed.
pub(super) fn send_after(hub: &Hub, account: &str) {
    if let Some(l) = hub.live(account) {
        let hold = hub.hold;
        drop(spectra_rt::spawn(async move {
            spectra_rt::time::sleep(hold + std::time::Duration::from_millis(1100)).await;
            l.wake.notify_one();
        }));
    }
}

/// A box delete becomes the last change `undo` takes back.
pub(super) fn held_box(hub: &Hub, account: &str, entry: i64) {
    send_after(hub, account);
    *hub.last_move.lock().unwrap() = Some(Held {
        boxes: vec![(account.to_string(), entry)],
        ..Held::default()
    });
}

/// `to`: a role (`archive`, `trash`, `spam`, `inbox`) or a mailbox id.
pub fn move_to(hub: &Arc<Hub>, ids: &[String], to: &str) -> Result<(), String> {
    let due = due(hub);
    let mut held = Held::default();
    let mut touched = Vec::new();
    for ((account, mailbox), ms) in group(hub, ids) {
        let target = {
            let s = hub.store.lock().unwrap();
            let boxes = s.mailboxes(Some(&account));
            match Role::parse(to) {
                Some(r) => boxes.into_iter().find(|b| b.role == r).map(|b| b.path),
                None => to
                    .strip_prefix(&format!("{account}/"))
                    .and_then(|p| boxes.into_iter().find(|b| b.path == p))
                    .map(|b| b.path),
            }
        };
        let Some(target) = target else {
            return Err(format!("{account} has no {to} mailbox"));
        };
        if target == mailbox {
            continue;
        }
        let local: Vec<i64> = ms.iter().map(|m| m.0).collect();
        let uids: Vec<u32> = ms.iter().map(|m| m.1).filter(|u| real(*u)).collect();
        let mut s = hub.store.lock().unwrap();
        s.move_local(&local, &target);
        let entry = (!uids.is_empty()).then(|| {
            s.outbox_hold(
                &account,
                &Op::Move {
                    mailbox: mailbox.clone(),
                    uids,
                    to: target,
                },
                due,
            )
        });
        drop(s);
        held.parts.push(Part {
            account: account.clone(),
            from: mailbox,
            entry,
            msgs: ms,
        });
        // The worker sends it once the window has passed.
        send_after(hub, &account);
        touched.push(account);
    }
    *hub.last_move.lock().unwrap() = Some(held);
    hub.changed(touched);
    Ok(())
}

/// Takes back the last move while its outbox entries wait; "gone" after.
pub fn undo(hub: &Arc<Hub>) -> Result<(), String> {
    let Some(held) = hub.last_move.lock().unwrap().take() else {
        return Err("gone".into());
    };
    let mut s = hub.store.lock().unwrap();
    // All or nothing: an entry already sent can't come back.
    if !held.parts.iter().all(|p| {
        p.entry
            .is_none_or(|e| s.outbox(&p.account).iter().any(|x| x.id == e))
    }) || !held.cats.iter().all(|c| {
        c.entry
            .is_none_or(|e| s.outbox(&c.account).iter().any(|x| x.id == e))
    }) || !held
        .boxes
        .iter()
        .all(|(a, e)| s.outbox(a).iter().any(|x| x.id == *e))
    {
        return Err("gone".into());
    }
    let mut touched = Vec::new();
    // An undone delete: the next sync brings the box and its mail back.
    for (a, e) in held.boxes {
        s.outbox_cancel(e);
        if let Some(l) = hub.live(&a) {
            l.wake.notify_one();
        }
        touched.push(a);
    }
    for c in held.cats {
        if let Some(e) = c.entry {
            s.outbox_cancel(e);
        }
        for (id, old) in &c.msgs {
            s.label_local(&[*id], &c.target, false);
            for o in old {
                s.label_local(&[*id], o, true);
            }
        }
        touched.push(c.account);
    }
    for p in held.parts {
        if let Some(e) = p.entry {
            s.outbox_cancel(e);
        }
        s.restore(&p.msgs, &p.from);
        touched.push(p.account);
    }
    drop(s);
    hub.changed(touched);
    Ok(())
}

/// With `whole`: every message of each id's conversation in the same
/// mailbox (a list row stands for its conversation).
pub fn expand(hub: &Hub, ids: Vec<String>, whole: bool) -> Vec<String> {
    if !whole {
        return ids;
    }
    let s = hub.store.lock().unwrap();
    let mut out = Vec::new();
    for w in ids {
        let Some(m) = super::convert::store_id(&w).and_then(|n| s.message(n)) else {
            continue;
        };
        for t in s.thread(&m.envelope.account, &m.thread) {
            let id = super::convert::wire_id(&t);
            if t.envelope.mailbox == m.envelope.mailbox && !out.contains(&id) {
                out.push(id);
            }
        }
    }
    out
}
