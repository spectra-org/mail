//! The window's mail requests: the sidebar, lists, conversations, bodies,
//! marks, moves and sends. Changes are local at once and go to the server
//! through the outbox.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use spectra_mail_core::model::{Body, Draft, Message, ViewInfo};
use spectra_rt::sync::oneshot;

use super::accounts::Ask;
use super::{Hub, convert};
use crate::content;
use crate::domain::draft::{Op, Original, build};
use crate::domain::mailbox::Role;
use crate::domain::message::parse;
use crate::domain::search::Query;
use crate::domain::view::{self, UNIFIED, View};
use crate::ports::store::{MailStore, Stored};

/// How long opening a mail waits for its body from the server.
const BODY_WAIT: Duration = Duration::from_secs(20);

pub fn tree(hub: &Hub) -> (Vec<ViewInfo>, Vec<spectra_mail_core::model::MailboxInfo>) {
    let cfg = hub.config();
    let s = hub.store.lock().unwrap();
    let mut views: Vec<ViewInfo> = UNIFIED
        .iter()
        .map(|(id, name, icon)| ViewInfo {
            id: (*id).into(),
            name: (*name).into(),
            icon: (*icon).into(),
            unread: view::parse(id, &[]).map_or(0, |v| s.view_unread(&v)),
        })
        .collect();
    for (i, v) in cfg.views.iter().enumerate() {
        let id = format!("view:{i}");
        views.push(ViewInfo {
            unread: view::parse(&id, &cfg.views).map_or(0, |v| s.view_unread(&v)),
            id,
            name: v.name.clone(),
            icon: "filter_list".into(),
        });
    }
    // In the accounts' order.
    let order: Vec<String> = hub
        .accounts
        .lock()
        .unwrap()
        .iter()
        .map(|l| l.name.clone())
        .collect();
    let mut boxes = s.mailbox_infos();
    boxes.retain(|b| order.contains(&b.account));
    boxes.sort_by_key(|b| order.iter().position(|a| *a == b.account));
    (views, boxes)
}

pub fn list(
    hub: &Hub,
    id: &str,
    query: &str,
    offset: u32,
    limit: u32,
) -> Result<(Vec<spectra_mail_core::model::Row>, u32), String> {
    let cfg = hub.config();
    let v = view::parse(id, &cfg.views).ok_or_else(|| format!("no view {id:?}"))?;
    let q = Query::parse(query);
    // A search with `in:`/`account:` alone looks everywhere, not just the view.
    let v = if !query.is_empty() && (q.in_.is_some() || q.account.is_some()) {
        View::Smart(Query::default())
    } else {
        v
    };
    let limit = if limit == 0 { 100 } else { limit.min(500) };
    Ok(hub.store.lock().unwrap().rows(&v, &q, offset, limit))
}

fn stored(hub: &Hub, wire: &str) -> Option<Stored> {
    hub.store.lock().unwrap().message(convert::store_id(wire)?)
}

/// The raw message: the cache, else the account's worker asks the server.
async fn raw(hub: &Hub, s: &Stored) -> Option<Vec<u8>> {
    if let Some(r) = hub.store.lock().unwrap().raw(s.id) {
        return Some(r);
    }
    let live = hub.live(&s.envelope.account)?;
    if s.envelope.uid == 0 || s.envelope.uid > i32::MAX as u32 {
        return None;
    }
    let (tx, rx) = oneshot::channel();
    live.asks
        .send(Ask::Body {
            mailbox: s.envelope.mailbox.clone(),
            uid: s.envelope.uid,
            reply: tx,
        })
        .ok()?;
    let r = spectra_rt::time::timeout(BODY_WAIT, rx)
        .await
        .ok()?
        .ok()??;
    hub.store.lock().unwrap().put_raw(s.id, &r);
    Some(r)
}

pub async fn body(hub: &Hub, wire: &str, original: Option<bool>) -> Result<Body, String> {
    let s = stored(hub, wire).ok_or("no such message")?;
    Ok(body_of(hub, &s, original).await)
}

async fn body_of(hub: &Hub, s: &Stored, original: Option<bool>) -> Body {
    let Some(r) = raw(hub, s).await else {
        return Body {
            missing: true,
            ..Default::default()
        };
    };
    let Some(p) = parse(&r) else {
        return Body {
            missing: true,
            ..Default::default()
        };
    };
    let sender = s.envelope.from.addr.to_lowercase();
    let (remote, orig) = {
        let pr = hub.prefs.lock().unwrap();
        (pr.remote.contains(&sender), pr.original.contains(&sender))
    };
    let cfg = hub.config();
    let original =
        original.unwrap_or(orig || cfg.html.look == spectra_mail_core::config::HtmlLook::Original);
    let theme = *hub.theme.lock().unwrap();
    content::body(&p, remote, original, theme)
}

/// A conversation, oldest first; bodies of the newest and the unread.
pub async fn thread(hub: &Hub, account: &str, thread: &str) -> Vec<Message> {
    let msgs = hub.store.lock().unwrap().thread(account, thread);
    let mut out = Vec::new();
    let last = msgs.len().saturating_sub(1);
    for (i, s) in msgs.iter().enumerate() {
        let want = i == last || !s.envelope.flags.seen;
        let cached = hub.store.lock().unwrap().raw(s.id);
        let parsed = cached.as_deref().and_then(parse);
        let mut m = convert::message(s, parsed.as_ref());
        if want {
            m.body = Some(body_of(hub, s, None).await);
        }
        out.push(m);
    }
    out
}

/// The wire ids by (account, mailbox) with their store ids and uids.
fn group(hub: &Hub, ids: &[String]) -> BTreeMap<(String, String), Vec<(i64, u32)>> {
    let s = hub.store.lock().unwrap();
    let mut g: BTreeMap<(String, String), Vec<(i64, u32)>> = BTreeMap::new();
    for w in ids {
        if let Some(m) = convert::store_id(w).and_then(|i| s.message(i)) {
            g.entry((m.envelope.account.clone(), m.envelope.mailbox.clone()))
                .or_default()
                .push((m.id, m.envelope.uid));
        }
    }
    g
}

/// A server uid (a message moved here locally has none yet).
fn real(uid: u32) -> bool {
    uid > 0 && uid <= i32::MAX as u32
}

pub fn mark(
    hub: &Arc<Hub>,
    ids: &[String],
    read: Option<bool>,
    flagged: Option<bool>,
) -> Result<(), String> {
    let g = group(hub, ids);
    let mut touched = Vec::new();
    for ((account, mailbox), ms) in g {
        let local: Vec<i64> = ms.iter().map(|m| m.0).collect();
        let uids: Vec<u32> = ms.iter().map(|m| m.1).filter(|u| real(*u)).collect();
        let mut s = hub.store.lock().unwrap();
        s.set_flags(&local, read, flagged);
        if !uids.is_empty() {
            s.outbox_push(
                &account,
                &Op::Flags {
                    mailbox,
                    uids,
                    seen: read,
                    flagged,
                },
            );
        }
        drop(s);
        if let Some(l) = hub.live(&account) {
            l.wake.notify_one();
        }
        touched.push(account);
    }
    hub.changed(touched);
    Ok(())
}

/// `to`: a role (`archive`, `trash`, `spam`, `inbox`) or a mailbox id.
pub fn move_to(hub: &Arc<Hub>, ids: &[String], to: &str) -> Result<(), String> {
    let g = group(hub, ids);
    let mut touched = Vec::new();
    for ((account, mailbox), ms) in g {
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
        if !uids.is_empty() {
            s.outbox_push(
                &account,
                &Op::Move {
                    mailbox,
                    uids,
                    to: target,
                },
            );
        }
        drop(s);
        if let Some(l) = hub.live(&account) {
            l.wake.notify_one();
        }
        touched.push(account);
    }
    hub.changed(touched);
    Ok(())
}

fn original(hub: &Hub, wire: &str) -> Option<Original> {
    let s = stored(hub, wire)?;
    Some(Original {
        message_id: s.envelope.message_id.clone(),
        references: s.envelope.references.clone(),
        subject: s.envelope.subject.clone(),
    })
}

/// Into the outbox; the worker sends it.
pub fn send(hub: &Arc<Hub>, d: &Draft) -> Result<(), String> {
    let live = hub
        .live(&d.account)
        .ok_or_else(|| format!("no account {:?}", d.account))?;
    let reply = (!d.reply_to.is_empty())
        .then(|| original(hub, &d.reply_to))
        .flatten();
    let forward = (!d.forward_of.is_empty())
        .then(|| original(hub, &d.forward_of))
        .flatten();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|t| t.as_secs() as i64)
        .unwrap_or(0);
    let mut d = d.clone();
    if forward.is_some()
        && let Some(s) = stored(hub, &d.forward_of)
        && let Some(r) = hub.store.lock().unwrap().raw(s.id)
    {
        let text = parse(&r).map(|p| p.text).unwrap_or_default();
        d.text = format!(
            "{}\n\n---------- Forwarded message ----------\nFrom: {}\nSubject: {}\n\n{}",
            d.text,
            s.envelope.from.shown(),
            s.envelope.subject,
            text
        );
    }
    let out =
        build(&d, &live.account, reply.as_ref(), forward.as_ref(), now).map_err(|e| match e {
            "no_recipient" => "add a recipient".to_string(),
            "bad_recipient" => "a recipient is not an address".to_string(),
            "not_your_address" => "that from-address isn't one of this account's".to_string(),
            e => e.to_string(),
        })?;
    hub.store.lock().unwrap().outbox_push(
        &live.name,
        &Op::Send {
            from: out.from,
            rcpt: out.rcpt,
            raw: out.raw,
        },
    );
    // The original is answered: mark it read.
    if let Some(r) = reply.and(Some(d.reply_to.clone())) {
        let _ = mark(hub, &[r], Some(true), None);
    }
    live.wake.notify_one();
    hub.recount();
    Ok(())
}
