//! Labels (M16): a label on or off at once in the store, to the server
//! through the outbox.

use std::sync::Arc;

use super::Hub;
use super::mail::{group, real};
use crate::domain::draft::Op;
use crate::domain::mailbox::LabelKind;
use crate::ports::store::MailStore;

/// `label`: a tag mailbox's id (`<account>/<path>`) of the mails' account.
pub fn label(hub: &Arc<Hub>, ids: &[String], label: &str, on: bool) -> Result<(), String> {
    let mut touched = Vec::new();
    for ((account, mailbox), ms) in group(hub, ids) {
        let mut s = hub.store.lock().unwrap();
        let tag = label
            .strip_prefix(&format!("{account}/"))
            .and_then(|p| {
                s.mailboxes(Some(&account))
                    .into_iter()
                    .find(|b| b.path == p && b.kind == LabelKind::Tag)
            })
            .map(|b| b.path)
            .ok_or_else(|| format!("{account} has no label {label:?}"))?;
        if on && tag == mailbox {
            continue;
        }
        let local: Vec<i64> = ms.iter().map(|m| m.0).collect();
        let uids: Vec<u32> = ms.iter().map(|m| m.1).filter(|u| real(*u)).collect();
        let message_ids: Vec<String> = local
            .iter()
            .filter_map(|i| s.message(*i))
            .map(|m| m.envelope.message_id)
            .collect();
        s.label_local(&local, &tag, on);
        if !on || !uids.is_empty() {
            s.outbox_push(
                &account,
                &Op::Label {
                    mailbox,
                    uids,
                    tag,
                    on,
                    message_ids,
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
