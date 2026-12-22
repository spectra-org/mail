//! Sending and drafts (M5): a send goes into the outbox; a draft is saved
//! here at once and to the account's Drafts folder through the outbox
//! (one pending save per draft: a newer one replaces it). Sending or
//! discarding a draft drops every copy of it. Never logs text or names.

use std::sync::Arc;

use spectra_mail_core::model::Draft;

use super::mail::{mark, original, stored};
use super::{Hub, convert};
use crate::domain::draft::{Extra, File, Op, build, read};
use crate::domain::mailbox::Role;
use crate::domain::message::{Flags, envelope};
use crate::ports::store::MailStore;

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |t| t.as_secs() as i64)
}

/// The type of a file by its name (enough for a mail client to open it).
fn mime_of(name: &str) -> &'static str {
    let ext = name
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    match ext.as_str() {
        "pdf" => "application/pdf",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "txt" | "md" => "text/plain",
        "html" | "htm" => "text/html",
        "zip" => "application/zip",
        "ics" => "text/calendar",
        _ => "application/octet-stream",
    }
}

/// The files a draft names, read now.
fn files(d: &Draft) -> Result<Vec<File>, String> {
    d.attachments
        .iter()
        .map(|p| {
            let path = std::path::Path::new(p);
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "attachment".into());
            let bytes =
                std::fs::read(path).map_err(|e| format!("can't read a file ({})", e.kind()))?;
            Ok(File {
                mime: mime_of(&name).into(),
                name,
                bytes,
            })
        })
        .collect()
}

fn drafts_box(hub: &Hub, account: &str) -> Option<String> {
    hub.store
        .lock()
        .unwrap()
        .mailboxes(Some(account))
        .into_iter()
        .find(|b| b.role == Role::Drafts)
        .map(|b| b.path)
}

/// Drops the outbox's pending saves and drops of one draft (a newer word
/// about it replaces them).
fn forget(hub: &Hub, account: &str, key: &str) {
    let mut s = hub.store.lock().unwrap();
    for e in s.outbox(account) {
        if e.op.draft_key() == Some(key) {
            s.outbox_cancel(e.id);
        }
    }
}

/// Every copy of a draft goes: here now, on the server through the outbox
/// (held `due` seconds, so a discard can be taken back by saving again).
fn drop_draft(hub: &Hub, account: &str, key: &str, due: i64) {
    let Some(mailbox) = drafts_box(hub, account) else {
        return;
    };
    forget(hub, account, key);
    let mut s = hub.store.lock().unwrap();
    s.draft_gone(account, &mailbox, key);
    let op = Op::DropDraft {
        mailbox,
        message_id: key.into(),
    };
    s.outbox_hold(account, &op, due);
}

fn message(
    hub: &Arc<Hub>,
    d: &Draft,
    draft: Option<&str>,
) -> Result<(crate::domain::draft::Outgoing, String), String> {
    let live = hub
        .live(&d.account)
        .ok_or_else(|| format!("no account {:?}", d.account))?;
    let reply = (!d.reply_to.is_empty())
        .then(|| original(hub, &d.reply_to))
        .flatten();
    let forward = (!d.forward_of.is_empty())
        .then(|| original(hub, &d.forward_of))
        .flatten();
    let mut d = d.clone();
    if draft.is_none()
        && forward.is_some()
        && let Some(s) = stored(hub, &d.forward_of)
        && let Some(r) = hub.store.lock().unwrap().raw(s.id)
    {
        let text = crate::domain::message::parse(&r)
            .map(|p| p.text)
            .unwrap_or_default();
        d.text = format!(
            "{}\n\n---------- Forwarded message ----------\nFrom: {}\nSubject: {}\n\n{}",
            d.text,
            s.envelope.from.shown(),
            s.envelope.subject,
            text
        );
    }
    let files = files(&d)?;
    let extra = Extra {
        files: &files,
        draft,
    };
    let out = build(
        &d,
        &live.account,
        reply.as_ref(),
        forward.as_ref(),
        now(),
        extra,
    )
    .map_err(|e| match e {
        "no_recipient" => "add a recipient".to_string(),
        "bad_recipient" => "a recipient is not an address".to_string(),
        "not_your_address" => "that from-address isn't one of this account's".to_string(),
        e => e.to_string(),
    })?;
    Ok((out, live.name.clone()))
}

/// Into the outbox; the worker sends it. A saved draft of it goes.
pub fn send(hub: &Arc<Hub>, d: &Draft) -> Result<(), String> {
    let (out, account) = message(hub, d, None)?;
    hub.store.lock().unwrap().outbox_push(
        &account,
        &Op::Send {
            from: out.from,
            rcpt: out.rcpt,
            raw: out.raw,
        },
    );
    if !d.draft_id.is_empty() {
        drop_draft(hub, &account, &d.draft_id, 0);
    }
    // The original is answered: mark it read.
    if !d.reply_to.is_empty() {
        let _ = mark(hub, std::slice::from_ref(&d.reply_to), Some(true), None);
    }
    if let Some(l) = hub.live(&account) {
        l.wake.notify_one();
    }
    hub.recount();
    hub.changed(vec![account]);
    Ok(())
}

/// Saves a draft (here at once, on the server through the outbox);
/// returns its key and the wire id of the local copy.
pub fn save_draft(hub: &Arc<Hub>, d: &Draft) -> Result<(String, String), String> {
    let mailbox = drafts_box(hub, &d.account).ok_or("this account has no Drafts folder")?;
    let key = if d.draft_id.is_empty() {
        String::new()
    } else {
        d.draft_id.clone()
    };
    let (out, account) = message(hub, d, Some(&key))?;
    let key = out.message_id.clone();
    let flags = Flags {
        seen: true,
        draft: true,
        ..Default::default()
    };
    let e = envelope(
        &account,
        &mailbox,
        0,
        flags,
        out.raw.len() as u32,
        &out.raw,
        Some(&out.raw),
    );
    forget(hub, &account, &key);
    let id = {
        let mut s = hub.store.lock().unwrap();
        let id = s.draft_local(&e, &out.raw);
        s.outbox_push(
            &account,
            &Op::SaveDraft {
                mailbox,
                message_id: key.clone(),
                raw: out.raw,
            },
        );
        id
    };
    if let Some(l) = hub.live(&account) {
        l.wake.notify_one();
    }
    hub.changed(vec![account]);
    let wire = hub
        .store
        .lock()
        .unwrap()
        .message(id)
        .map(|s| convert::wire_id(&s))
        .unwrap_or_default();
    Ok((key, wire))
}

/// Discards a draft; saving it again within `Hub::hold` takes it back.
pub fn discard_draft(hub: &Arc<Hub>, account: &str, key: &str) -> Result<(), String> {
    let due = now() + hub.hold.as_secs_f64().ceil() as i64;
    drop_draft(hub, account, key, due);
    let h = Arc::clone(hub);
    let account_owned = account.to_string();
    let wait = hub.hold + std::time::Duration::from_millis(1100);
    drop(spectra_rt::spawn(async move {
        spectra_rt::time::sleep(wait).await;
        if let Some(l) = h.live(&account_owned) {
            l.wake.notify_one();
        }
    }));
    hub.changed(vec![account.to_string()]);
    Ok(())
}

/// A saved draft (ours or another client's) back into a Draft to edit:
/// its files into the cache (their paths), what it answers by wire id.
pub async fn open_draft(hub: &Arc<Hub>, wire: &str) -> Result<Draft, String> {
    let s = stored(hub, wire).ok_or("no such message")?;
    let raw = super::mail::raw(hub, &s)
        .await
        .ok_or("offline: not fetched yet")?;
    let r = read(&raw).ok_or("not a mail")?;
    let mut d = r.draft;
    d.account = s.envelope.account.clone();
    if d.draft_id.is_empty() {
        d.draft_id = s.envelope.message_id.clone();
    }
    if !r.in_reply_to.is_empty() {
        let thread = hub.store.lock().unwrap().thread(
            &s.envelope.account,
            &crate::domain::thread::key(&s.envelope),
        );
        if let Some(o) = thread
            .iter()
            .find(|m| m.envelope.message_id == r.in_reply_to)
        {
            d.reply_to = convert::wire_id(o);
        }
    }
    let n = crate::domain::message::parse::attachments(&raw).len();
    if n > 0 {
        let dir = super::files::attachment(hub, wire, None, None).await?;
        d.attachments = std::fs::read_dir(&dir)
            .map_err(|e| e.kind().to_string())?
            .filter_map(|e| e.ok())
            .map(|e| e.path().display().to_string())
            .collect();
        d.attachments.sort();
    }
    Ok(d)
}
