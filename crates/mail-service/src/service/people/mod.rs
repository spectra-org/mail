//! Senders and recipients as Contacts' people (M19): the service asks
//! Contacts once per list page or conversation for the addresses it has no
//! answer for and puts `contact` into what it sends; the contact card and
//! Add to contacts go through here too. The window never talks to Contacts
//! (but to run its `app --contact`), the daemon sees none of it. Logs:
//! counts only.

mod cache;

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use spectra_mail_core::model::{Message, Row};
use spectra_mail_core::people::{Person, Who, address_of, split_name};
use spectra_mail_core::recipients::Completion;

pub use cache::{Cache, MAX};

use super::Hub;
use crate::ports::directory::Heard;

/// Asks Contacts about the addresses not asked yet (one batch).
async fn ask<'a>(hub: &Hub, all: impl IntoIterator<Item = &'a str>) {
    let missing = hub.people.lock().unwrap().missing(all);
    if missing.is_empty() {
        return;
    }
    let Some(looked) = hub.directory.lookup(&missing).await else {
        return;
    };
    eprintln!(
        "mail: lookup {}, {} known",
        missing.len(),
        looked.known.len()
    );
    hub.people.lock().unwrap().put(&missing, looked);
}

/// A list page: the sender's contact and the first recipient's.
pub async fn rows(hub: &Hub, rows: &mut [Row]) {
    ask(
        hub,
        rows.iter()
            .flat_map(|r| [r.from_addr.as_str(), r.to_addr.as_str()]),
    )
    .await;
    let c = hub.people.lock().unwrap();
    let of = |a: &str| c.get(a).flatten().cloned();
    for r in rows {
        r.contact = of(&r.from_addr);
        r.to_contact = of(&r.to_addr);
    }
}

/// A conversation: the sender and every recipient of each mail.
pub async fn messages(hub: &Hub, msgs: &mut [Message]) {
    let addrs: Vec<String> = msgs
        .iter()
        .flat_map(|m| {
            std::iter::once(m.from_addr.to_lowercase())
                .chain(m.to.iter().chain(&m.cc).map(|x| address_of(x)))
        })
        .collect();
    ask(hub, addrs.iter().map(String::as_str)).await;
    let c = hub.people.lock().unwrap();
    for m in msgs {
        let mine = std::iter::once(m.from_addr.to_lowercase())
            .chain(m.to.iter().chain(&m.cc).map(|x| address_of(x)));
        for a in mine {
            if let Some(k) = c.get(&a).flatten() {
                m.contacts.insert(a, k.clone());
            }
        }
    }
}

/// The compose window's recipients (M22): each one Contacts answered.
pub async fn whom(hub: &Hub, mailboxes: &[String]) -> Vec<Who> {
    let addrs: Vec<String> = mailboxes.iter().map(|m| address_of(m)).collect();
    ask(hub, addrs.iter().map(String::as_str)).await;
    let c = hub.people.lock().unwrap();
    let mut out: Vec<Who> = Vec::new();
    for a in addrs {
        if out.iter().any(|w| w.address == a) {
            continue;
        }
        if let Some(k) = c.get(&a) {
            out.push(Who {
                contact: k.cloned(),
                address: a,
            });
        }
    }
    out
}

/// The card of one address: the contact whole, else the address alone.
pub async fn person(hub: &Hub, address: &str) -> Person {
    let a = address_of(address);
    ask(hub, [a.as_str()]).await;
    let known = hub.people.lock().unwrap().get(&a).flatten().cloned();
    let Some(k) = known else {
        return Person {
            address: a,
            ..Default::default()
        };
    };
    match hub.directory.person(&k.id).await {
        Some(p) => Person { address: a, ..p },
        None => Person {
            address: a,
            known: true,
            id: k.id,
            name: k.name,
            photo: k.photo,
            ..Default::default()
        },
    }
}

/// Add to contacts (CA1): a new contact from the header's name.
pub async fn add(hub: &Hub, name: &str, address: &str) -> Result<String, String> {
    let a = address_of(address);
    let (given, family) = split_name(name, &a);
    let id = hub.directory.create(&given, &family, &a).await?;
    forget(hub);
    Ok(id)
}

/// Add to existing: the address as one more of contact `id`.
pub async fn add_to(hub: &Hub, id: &str, address: &str) -> Result<(), String> {
    hub.directory.add_address(id, &address_of(address)).await?;
    forget(hub);
    Ok(())
}

/// Undo of an add: the new contact deleted, or the address taken off.
pub async fn undo(hub: &Hub, id: &str, address: &str, created: bool) -> Result<(), String> {
    match created {
        true => hub.directory.delete(id).await?,
        false => {
            hub.directory
                .remove_address(id, &address_of(address))
                .await?
        }
    }
    forget(hub);
    Ok(())
}

/// Contacts' people for Add to existing.
pub async fn search(hub: &Hub, query: &str) -> Vec<Completion> {
    let mut items = hub
        .directory
        .complete(query.trim(), 8)
        .await
        .unwrap_or_default();
    items.retain(|c| c.kind == "contact" && !c.id.is_empty());
    items
}

/// Drops every answer and has the windows ask again.
fn forget(hub: &Hub) {
    hub.people.lock().unwrap().clear();
    redraw(hub);
}

fn redraw(hub: &Hub) {
    let names = hub
        .accounts
        .lock()
        .unwrap()
        .iter()
        .map(|l| l.name.clone())
        .collect();
    hub.changed(names);
}

fn heard(hub: &Hub, h: Heard) {
    match h {
        Heard::Hello { pid, card } => {
            let was = hub.contacts_card.swap(card, Ordering::Relaxed);
            let other = hub.people.lock().unwrap().saw(pid);
            if other || was != card {
                hub.people.lock().unwrap().clear();
                redraw(hub);
            }
        }
        Heard::Changed => forget(hub),
    }
}

/// While a window is open: one connection to Contacts held (started once
/// per run, as for completion), its `changed` and a new process heard.
pub async fn listen(hub: Arc<Hub>) {
    let open = |hub: &Hub| hub.windows.load(Ordering::Relaxed) > 0;
    loop {
        while !open(&hub) {
            spectra_rt::time::sleep(Duration::from_secs(1)).await;
        }
        let h = hub.clone();
        let on = move |e: Heard| heard(&h, e);
        let closed = async {
            while open(&hub) {
                spectra_rt::time::sleep(Duration::from_secs(1)).await;
            }
        };
        spectra_rt::future::or(hub.directory.listen(&on), closed).await;
        let had = hub.contacts_card.swap(false, Ordering::Relaxed);
        if had {
            hub.recount();
        }
        // Gone, or none (or too old) there: asked again a little later.
        spectra_rt::time::sleep(Duration::from_secs(if had { 3 } else { 15 })).await;
    }
}
