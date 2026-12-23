//! The outbox (M5): flag changes, moves and sends wait here until the
//! server took them; a failed one stays for the next round (offline: all
//! of them), a refused draft save at once. A send keeps a copy in Sent
//! unless the provider does.

use std::sync::Arc;

use spectra_mail_core::config::AccountConfig;

use super::Hub;
use super::accounts::Live;
use crate::domain::draft::Op;
use crate::domain::mailbox::Role;
use crate::ports::RemoteError;
use crate::ports::provider::Provider;
use crate::ports::remote::RemoteMail;
use crate::ports::store::MailStore;

/// After this many tries a send is given up (its error stays in the log).
const MAX_TRIES: u32 = 20;

pub async fn run(
    hub: &Arc<Hub>,
    live: &Live,
    remote: &mut dyn RemoteMail,
    p: &dyn Provider,
    settled: &AccountConfig,
    secret: &str,
) -> Result<(), RemoteError> {
    // A held move waits for its undo window (its timer wakes the worker).
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    let pending: Vec<_> = hub
        .store
        .lock()
        .unwrap()
        .outbox(&live.name)
        .into_iter()
        .filter(|e| e.due <= now)
        .collect();
    if pending.is_empty() {
        return Ok(());
    }
    let sent_box = hub
        .store
        .lock()
        .unwrap()
        .mailboxes(Some(&live.name))
        .into_iter()
        .find(|b| b.role == Role::Sent)
        .map(|b| b.path);
    let mut done = 0;
    for e in pending {
        let r = match &e.op {
            Op::Send { from, rcpt, raw } => {
                let r = p.sender(settled, secret).send(from, rcpt, raw).await;
                if r.is_ok()
                    && !remote.capabilities().saves_sent
                    && let Some(sent) = &sent_box
                    && let Err(err) = remote.append(sent, raw, true).await
                {
                    eprintln!("mail: {}: sent, but no copy in Sent ({err})", live.name);
                }
                r
            }
            op => remote.apply(op).await,
        };
        match r {
            Ok(()) => {
                hub.store.lock().unwrap().outbox_done(e.id);
                done += 1;
            }
            Err(RemoteError::Network(w)) => return Err(RemoteError::Network(w)),
            // A refused draft is not sent again: each try may leave a copy
            // (Bridge keeps them in Recovered Messages). It stays here; the
            // next save tries again.
            Err(err) if matches!(e.op, Op::SaveDraft { .. }) => {
                eprintln!(
                    "mail: {}: draft save {} refused, kept here ({err})",
                    live.name, e.id
                );
                hub.store.lock().unwrap().outbox_done(e.id);
            }
            // A refused folder or label change is not tried again: the next
            // sync shows the server's boxes as they are.
            Err(err)
                if matches!(
                    e.op,
                    Op::CreateBox { .. } | Op::RenameBox { .. } | Op::DeleteBox { .. }
                ) =>
            {
                eprintln!("mail: {}: box change {} refused ({err})", live.name, e.id);
                hub.store.lock().unwrap().outbox_done(e.id);
                live.wake.notify_one();
            }
            Err(err) if e.tries + 1 >= MAX_TRIES => {
                eprintln!(
                    "mail: {}: outbox entry {} given up ({err})",
                    live.name, e.id
                );
                hub.store.lock().unwrap().outbox_done(e.id);
            }
            Err(err) => {
                eprintln!("mail: {}: outbox entry {} failed ({err})", live.name, e.id);
                hub.store.lock().unwrap().outbox_retry(e.id);
            }
        }
    }
    if done > 0 {
        hub.recount();
        // Sync again soon: the server's copy of what changed.
        live.wake.notify_one();
    }
    Ok(())
}

/// Copies of our drafts that the server kept aside after refusing them go
/// (M18); a failure here waits for the next round.
pub async fn tidy(hub: &Hub, live: &Live, remote: &mut dyn RemoteMail) -> Result<(), RemoteError> {
    let ids = hub.store.lock().unwrap().draft_ids(&live.name);
    match remote.tidy(&ids).await {
        Ok(0) => {}
        Ok(n) => eprintln!("mail: {}: {n} refused draft copies removed", live.name),
        Err(RemoteError::Network(w)) => return Err(RemoteError::Network(w)),
        Err(e) => eprintln!("mail: {}: refused draft copies stay ({e})", live.name),
    }
    Ok(())
}
