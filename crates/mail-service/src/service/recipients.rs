//! Completion and groups from the Contacts app (C1, CG3), with the
//! addresses seen in mail behind them (and alone when Contacts is not there).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use spectra_mail_core::model::Draft;
use spectra_mail_core::recipients::{Completion, Expanded};

use super::Hub;
use crate::domain::draft::groups;
use crate::ports::store::MailStore;

/// Rows offered while an address is typed.
const LIMIT: u32 = 8;

pub async fn complete(hub: &Arc<Hub>, query: &str) -> Vec<Completion> {
    let q = query.trim();
    if q.is_empty() {
        return Vec::new();
    }
    let mut items = hub.directory.complete(q, LIMIT).await.unwrap_or_default();
    let mut known: HashSet<String> = items.iter().map(|c| c.address.to_lowercase()).collect();
    let seen = hub.store.lock().unwrap().contacts(q, LIMIT);
    for (name, address) in seen {
        if items.len() >= LIMIT as usize + 2 {
            break;
        }
        if known.insert(address.to_lowercase()) {
            items.push(Completion {
                kind: "seen".into(),
                name,
                address,
                ..Default::default()
            });
        }
    }
    items
}

pub async fn expand(hub: &Arc<Hub>, group: &str) -> Result<Expanded, String> {
    hub.directory.expand(group).await
}

/// The draft with its groups as they are now in Contacts (or as picked,
/// when Contacts does not answer).
pub async fn resolve(hub: &Arc<Hub>, d: &Draft) -> Draft {
    let mut now = HashMap::new();
    for g in &d.groups {
        match hub.directory.expand(&g.id).await {
            Ok(e) => {
                now.insert(g.id.clone(), e.addresses);
            }
            Err(e) => eprintln!("mail: a group as picked ({e})"),
        }
    }
    groups::resolve(d, &now)
}

/// Tells Contacts whom a sent mail went to (in the background).
pub fn used(hub: &Arc<Hub>, d: &Draft) {
    let addresses = groups::recipients(d);
    let hub = hub.clone();
    drop(spectra_rt::spawn(async move {
        hub.directory.used(addresses).await
    }));
}
