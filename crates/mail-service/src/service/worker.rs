//! One account's worker: signs in, syncs every mailbox (the inbox first),
//! runs the outbox, then waits for push (IDLE on the inbox), a poll's
//! timer, a wake (`sync`, a new outbox entry) or a question (a body).
//! Offline it waits and tries again; the cache still reads.

use std::sync::Arc;
use std::time::Duration;

use spectra_mail_core::model::Status;
use spectra_rt::sync::mpsc;
use spectra_rt::time::Instant;
use spectra_secret::SecretError;

use super::accounts::{Ask, Live};
use super::{Hub, notify, outbox};
use crate::adapters;
use crate::domain::mailbox::Role;
use crate::ports::RemoteError;
use crate::ports::provider::Provider;
use crate::ports::push::Push;
use crate::ports::remote::RemoteMail;
use crate::ports::store::MailStore;

/// Between tries while offline (doubling up to `MAX_BACKOFF`).
const BACKOFF: Duration = Duration::from_secs(5);
const MAX_BACKOFF: Duration = Duration::from_secs(300);
/// Between tries of a refused password that may pass (`Hub::settle`).
const RETRY: Duration = Duration::from_secs(1);
const MAX_RETRY: Duration = Duration::from_secs(15);

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn status(hub: &Hub, live: &Live, s: Status, why: &str) {
    if live.set_status(s, why) {
        hub.recount();
    }
}

pub async fn run(hub: Arc<Hub>, live: Arc<Live>, mut asks: mpsc::UnboundedReceiver<Ask>) {
    let Some(p) = adapters::provider(&live.account.kind) else {
        status(&hub, &live, Status::Off, "unknown kind");
        return;
    };
    let mut backoff = BACKOFF;
    let mut retry = RETRY;
    // Since the server first refused the password; cleared by a login.
    let mut refused: Option<Instant> = None;
    loop {
        let why = match session(&hub, &live, p, &mut asks, &mut refused).await {
            Ok(()) => return,
            Err(Stop::Refused(why)) => {
                let left = hub
                    .settle
                    .saturating_sub(refused.get_or_insert_with(Instant::now).elapsed());
                if p.refusal_may_pass() && !left.is_zero() {
                    eprintln!(
                        "mail: {}: password refused, trying again (the server may still be starting)",
                        live.name
                    );
                    wait(&live, &mut asks, retry.min(left)).await;
                    retry = (retry * 2).min(MAX_RETRY);
                    continue;
                }
                why
            }
            Err(Stop::SignIn(why)) => why,
            Err(Stop::Locked) => {
                status(&hub, &live, Status::Offline, "keyring_locked");
                eprintln!("mail: {}: waiting for the keyring to unlock", live.name);
                until_unlocked(&hub, &live, &mut asks).await;
                continue;
            }
            Err(Stop::Offline(why)) => {
                status(&hub, &live, Status::Offline, &why);
                eprintln!("mail: {}: offline ({why})", live.name);
                wait(&live, &mut asks, backoff).await;
                backoff = (backoff * 2).min(MAX_BACKOFF);
                continue;
            }
        };
        status(&hub, &live, Status::SignIn, &why);
        eprintln!("mail: {}: sign in needed", live.name);
        // A new password (the window's sign-in) restarts the worker.
        wait(&live, &mut asks, MAX_BACKOFF).await;
        backoff = BACKOFF;
        retry = RETRY;
    }
}

/// Until the keyring unlocks (never a prompt: the lock screen or the user
/// unlocks it) or a wake; questions meanwhile get "not now".
async fn until_unlocked(hub: &Hub, live: &Live, asks: &mut mpsc::UnboundedReceiver<Ask>) {
    let mut unlocked = hub.secrets.wait_unlocked();
    loop {
        spectra_rt::select! {
            _ = &mut unlocked => return,
            _ = live.wake.notified() => return,
            Some(a) = asks.recv() => match a {
                Ask::Body { reply, .. } => drop(reply.send(None)),
            },
        }
    }
}

/// Waits `d` or for a wake; questions meanwhile get "not now".
async fn wait(live: &Live, asks: &mut mpsc::UnboundedReceiver<Ask>, d: Duration) {
    let until = Instant::now() + d;
    loop {
        spectra_rt::select! {
            _ = spectra_rt::time::sleep_until(until) => return,
            _ = live.wake.notified() => return,
            Some(a) = asks.recv() => match a {
                Ask::Body { reply, .. } => drop(reply.send(None)),
            },
        }
    }
}

enum Stop {
    SignIn(String),
    /// The server refused the password (Bridge also while it starts).
    Refused(String),
    Offline(String),
    /// The keyring is locked: nothing reads it (or starts Bridge) until it unlocks.
    Locked,
}

impl From<RemoteError> for Stop {
    fn from(e: RemoteError) -> Stop {
        match e {
            RemoteError::Auth => Stop::Refused("the server refused the password".into()),
            e => Stop::Offline(e.to_string()),
        }
    }
}

async fn session(
    hub: &Arc<Hub>,
    live: &Arc<Live>,
    p: &'static dyn Provider,
    asks: &mut mpsc::UnboundedReceiver<Ask>,
    refused: &mut Option<Instant>,
) -> Result<(), Stop> {
    let cfg = hub.config();
    let settled = p.settle(&live.account.config, &cfg);
    // The secret before `ready`: Bridge reads its own key from the keyring
    // as it starts and would ask to unlock it.
    let secret = live.secret.resolve(&hub.secrets).await.map_err(|e| {
        if e.locked() {
            Stop::Locked
        } else {
            Stop::SignIn(e.to_string())
        }
    })?;
    if p.needs_keyring(&cfg) && hub.secrets.get(&live.secret.key).await == Err(SecretError::Locked)
    {
        return Err(Stop::Locked);
    }
    p.ready(&settled, &cfg).await.map_err(Stop::Offline)?;
    status(hub, live, Status::Connecting, "");
    let mut remote = p.connect(&settled, &secret).await?;
    *refused = None;
    let mut push: Option<Box<dyn Push>> = None;
    let mut first = true;
    loop {
        // The outbox first: the window's changes reach the server before a
        // sync reads its flags back (the store keeps pending ones anyway).
        outbox::run(hub, live, remote.as_mut(), p, &settled, &secret).await?;
        outbox::tidy(hub, live, remote.as_mut()).await?;
        sync_all(hub, live, remote.as_mut(), first).await?;
        first = false;
        status(hub, live, Status::Online, "");
        let poll = Duration::from_secs(u64::from(hub.config().sync.poll_minutes.max(1)) * 60);
        if push.is_none() && remote.capabilities().push {
            push = p.push(&settled, &secret).await.ok().flatten();
        }
        let inbox = inbox_path(hub, &live.name);
        // Waits for one of: push, the poll's time, a wake, a question. An
        // IDLE cut short can't go on: its session is opened again.
        loop {
            let pushed = async {
                match push.as_mut() {
                    Some(px) => match px.wait(&inbox, poll).await {
                        Ok(_) => Woke::Pushed,
                        Err(e) => Woke::Failed(e),
                    },
                    None => {
                        spectra_rt::time::sleep(poll).await;
                        Woke::Pushed
                    }
                }
            };
            let woke = async {
                live.wake.notified().await;
                Woke::Wake
            };
            let asked = async {
                match asks.recv().await {
                    Some(a) => Woke::Ask(a),
                    None => std::future::pending().await,
                }
            };
            match spectra_rt::future::or(pushed, spectra_rt::future::or(woke, asked)).await {
                Woke::Pushed => break,
                Woke::Wake => {
                    push = None;
                    break;
                }
                Woke::Failed(e) => {
                    eprintln!("mail: {}: push stopped ({e})", live.name);
                    push = None;
                    break;
                }
                Woke::Ask(Ask::Body {
                    mailbox,
                    uid,
                    reply,
                }) => {
                    push = None;
                    let body = remote.body(&mailbox, uid).await?;
                    let _ = reply.send(body);
                    if push.is_none() && remote.capabilities().push {
                        push = p.push(&settled, &secret).await.ok().flatten();
                    }
                }
            }
        }
    }
}

enum Woke {
    Pushed,
    Wake,
    Failed(RemoteError),
    Ask(Ask),
}

fn inbox_path(hub: &Hub, account: &str) -> String {
    hub.store
        .lock()
        .unwrap()
        .mailboxes(Some(account))
        .into_iter()
        .find(|b| b.role == Role::Inbox)
        .map(|b| b.path)
        .unwrap_or_else(|| "INBOX".into())
}

/// Every mailbox, the inbox first; new mail in the notified mailboxes
/// becomes a notification once all are synced (never in a mailbox seen
/// for the first time).
async fn sync_all(
    hub: &Arc<Hub>,
    live: &Live,
    remote: &mut dyn RemoteMail,
    first: bool,
) -> Result<(), Stop> {
    let name = &live.name;
    let mut boxes = remote.mailboxes().await?;
    boxes.retain(|b| b.selectable);
    boxes.sort_by_key(crate::domain::mailbox::sort_key);
    {
        // A box made or renamed here and not sent yet: this list is older
        // than it; the outbox's next round sends it, then a sync follows.
        use crate::domain::draft::Op;
        let mut s = hub.store.lock().unwrap();
        let pending = s.outbox(name);
        if pending
            .iter()
            .any(|e| matches!(e.op, Op::CreateBox { .. } | Op::RenameBox { .. }))
        {
            live.wake.notify_one();
            return Ok(());
        }
        // A held delete: kept away until it is sent or undone.
        let deleted: Vec<String> = pending
            .into_iter()
            .filter_map(|e| match e.op {
                Op::DeleteBox { path } => Some(path),
                _ => None,
            })
            .collect();
        crate::domain::mailbox::without(&mut boxes, &deleted);
        s.put_mailboxes(name, &boxes);
    }
    let cfg = hub.config();
    let bodies_since = now() - i64::from(cfg.sync.bodies_days) * 86_400;
    let mut any = false;
    // Announced after the pass: a mail's category box syncs after the inbox.
    let mut news = Vec::new();
    for b in &boxes {
        let (local, known) = {
            let s = hub.store.lock().unwrap();
            (s.sync_state(name, &b.path), s.uids(name, &b.path))
        };
        let had = local.is_some();
        let changes = remote.changes(&b.path, local, &known, bodies_since).await?;
        if changes.is_empty() && had {
            continue;
        }
        let new = hub.store.lock().unwrap().apply(name, &b.path, &changes);
        any = true;
        if had && !new.is_empty() && !changes.reset {
            news.push((b.role, new));
        }
    }
    for (role, new) in news {
        notify::new_mail(hub, live, role, &new);
    }
    if first {
        let pruned = hub.store.lock().unwrap().prune_bodies(bodies_since);
        if pruned > 0 {
            eprintln!("mail: {name}: {pruned} old bodies dropped from the cache");
        }
    }
    if any || first {
        hub.changed(vec![name.clone()]);
    }
    Ok(())
}
