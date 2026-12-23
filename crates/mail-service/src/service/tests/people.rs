//! M19 through the service, against a fake Contacts socket (C3): rows and
//! messages carry the contact once Contacts knows the sender; Add to
//! contacts and its Undo redraw the list; Contacts' own `changed` does
//! too; the state says the card is offered.

use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use spectra_mail_core::model::{Row, Status};
use spectra_mail_core::people::Who;
use spectra_mail_core::protocol::{ClientMsg, Role, ServerMsg};
use spectra_rt::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, NextLine};
use spectra_rt::net::UnixListener;
use spectra_rt::sync::broadcast;
use spectra_secret::FakeStore;
use spectra_servicekit::link::Link;

use super::harness::*;
use crate::adapters::contacts::ContactsSocket;

#[derive(Default)]
struct Book {
    /// (id, name, addresses)
    people: Vec<(String, String, Vec<String>)>,
    asked: usize,
}

/// A Contacts that speaks C3; `changed` goes out on every held connection.
async fn fake_contacts(sock: &std::path::Path) -> (Arc<Mutex<Book>>, broadcast::Sender<()>) {
    let book = Arc::new(Mutex::new(Book::default()));
    let (changed, _) = broadcast::channel(8);
    let l = UnixListener::bind(sock).unwrap();
    let (b, ch) = (book.clone(), changed.clone());
    spectra_rt::spawn(async move {
        while let Ok((s, _)) = l.accept().await {
            let (book, mut rx) = (b.clone(), ch.subscribe());
            spectra_rt::spawn(async move {
                let mut w = s.clone();
                let hello = json!({"type": "hello", "version": 1, "pid": 4242,
                    "features": ["lookup", "add_address", "remove_address", "default_book"]});
                w.write_all(format!("{hello}\n").as_bytes()).await.unwrap();
                let mut lines = BufReader::new(s).lines();
                loop {
                    let l = spectra_rt::select! {
                        l = lines.next_line() => match l { Ok(Some(l)) => l, _ => return },
                        _ = rx.recv() => {
                            if w.write_all(b"{\"type\":\"changed\"}\n").await.is_err() { return; }
                            continue;
                        }
                    };
                    let v: Value = serde_json::from_str(&l).unwrap();
                    let req = v["req"].clone();
                    let answer = answer(&book, &v, req);
                    if let Some(a) = answer {
                        w.write_all(format!("{a}\n").as_bytes()).await.unwrap();
                    }
                }
            });
        }
    });
    (book, changed)
}

fn answer(book: &Mutex<Book>, v: &Value, req: Value) -> Option<Value> {
    let mut b = book.lock().unwrap();
    let saved = |id: &str| json!({"type": "saved", "req": req, "ok": true, "id": id});
    Some(match v["type"].as_str()? {
        "lookup" => {
            b.asked += 1;
            let items: Vec<Value> = v["addresses"]
                .as_array()?
                .iter()
                .filter_map(|a| {
                    let a = a.as_str()?.to_lowercase();
                    let (id, name, _) = b.people.iter().find(|p| p.2.contains(&a))?;
                    Some(json!({"address": a, "id": id, "name": name, "photo": "", "book": "me/contacts", "writable": true}))
                })
                .collect();
            json!({"type": "found", "req": req, "items": items})
        }
        "get" => {
            let id = v["id"].as_str()?;
            let c = b.people.iter().find(|p| p.0 == id).map(|(id, name, mails)| json!({
                "id": id, "name": name, "org": "Nordlicht", "book": "me/contacts", "writable": true,
                "emails": mails.iter().map(|m| json!({"value": m, "kinds": ["work"]})).collect::<Vec<_>>()
            }));
            json!({"type": "contact", "req": req, "contact": c})
        }
        "save" => {
            let c = &v["contact"];
            assert!(v.get("book").is_none_or(Value::is_null), "the default book");
            let name = format!("{} {}", c["given"].as_str()?, c["family"].as_str()?);
            let mail = c["emails"][0]["value"].as_str()?.to_string();
            let id = format!("me/contacts/{}.vcf", b.people.len());
            b.people.push((id.clone(), name.trim().into(), vec![mail]));
            saved(&id)
        }
        "delete" => {
            let id = v["id"].as_str()?;
            b.people.retain(|p| p.0 != id);
            saved(id)
        }
        "add_address" | "remove_address" => {
            let (id, a) = (v["id"].as_str()?, v["address"].as_str()?.to_string());
            let p = b.people.iter_mut().find(|p| p.0 == id)?;
            p.2.retain(|m| *m != a);
            if v["type"] == "add_address" {
                p.2.push(a);
            }
            saved(id)
        }
        _ => return None,
    })
}

async fn list(app: &mut Link, seq: u64) -> Vec<Row> {
    ask(
        app,
        ClientMsg::List {
            seq,
            view: "unified:inbox".into(),
            query: String::new(),
            offset: 0,
            limit: 50,
        },
        |m| match m {
            ServerMsg::List { seq: s, rows, .. } if s == seq => Some(rows),
            _ => None,
        },
    )
    .await
}

async fn whom(app: &mut Link, seq: u64, addresses: Vec<String>) -> Vec<Who> {
    ask(app, ClientMsg::Whom { seq, addresses }, |m| match m {
        ServerMsg::Whom { seq: s, items } if s == seq => Some(items),
        _ => None,
    })
    .await
}

async fn changed(app: &mut Link) {
    app.within(WAIT, |m| {
        matches!(m, ServerMsg::Changed { .. }).then_some(())
    })
    .await
    .expect("changed");
}

#[spectra_rt::test]
async fn senders_become_contacts_and_back() {
    let s = served(2).await;
    let dir = tempfile::tempdir().unwrap();
    let csock = dir.path().join("contacts.sock");
    let (book, contacts_changed) = fake_contacts(&csock).await;
    let _r = start_with(
        dir.path(),
        s.config.clone(),
        Arc::new(FakeStore::default()),
        Arc::new(ContactsSocket::at(csock)),
    )
    .await;
    let (mut app, _) = client(dir.path(), Role::App).await;
    state_where(&mut app, |st| {
        st.contacts && st.accounts.iter().all(|a| a.status == Status::Online)
    })
    .await;

    let rows = list(&mut app, 1).await;
    assert!(!rows.is_empty());
    assert!(rows.iter().all(|r| r.contact.is_none()), "nobody known yet");
    let asked = book.lock().unwrap().asked;
    list(&mut app, 2).await;
    assert_eq!(book.lock().unwrap().asked, asked, "strangers are kept too");
    let who = rows[0].from_addr.clone();

    // Add to contacts (CA1): a new contact, the list redrawn with it.
    let (id, created) = ask(
        &mut app,
        ClientMsg::PersonAdd {
            seq: 3,
            name: "Maya Lindqvist".into(),
            address: who.clone(),
        },
        |m| match m {
            ServerMsg::PersonAdded {
                seq: 3,
                id,
                created,
            } => Some((id, created)),
            _ => None,
        },
    )
    .await;
    assert!(created);
    let rows = list(&mut app, 4).await;
    let r = rows.iter().find(|r| r.from_addr == who).unwrap();
    assert_eq!(
        r.contact.as_ref().map(|c| c.name.as_str()),
        Some("Maya Lindqvist")
    );
    let p = ask(
        &mut app,
        ClientMsg::Person {
            seq: 5,
            address: who.to_uppercase(),
        },
        |m| match m {
            ServerMsg::Person { seq: 5, person } => Some(person),
            _ => None,
        },
    )
    .await;
    assert!(p.known);
    assert_eq!(
        (p.id.as_str(), p.company.as_str()),
        (id.as_str(), "Nordlicht")
    );
    assert_eq!(p.address, who.to_lowercase());
    assert_eq!(p.emails[0].kinds, ["work"]);

    // Undo: gone again.
    let e = done(
        &mut app,
        ClientMsg::PersonUndo {
            seq: 6,
            id: id.clone(),
            address: who.clone(),
            created: true,
        },
        6,
    )
    .await;
    assert_eq!(e, "");
    let rows = list(&mut app, 7).await;
    assert!(rows.iter().all(|r| r.contact.is_none()));

    // Contacts learns someone by itself and says `changed`: redrawn.
    book.lock().unwrap().people.push((
        "me/contacts/x.vcf".into(),
        "Elena Rossi".into(),
        vec![who.clone()],
    ));
    contacts_changed.send(()).unwrap();
    changed(&mut app).await;
    let rows = list(&mut app, 8).await;
    let r = rows.iter().find(|r| r.from_addr == who).unwrap();
    assert_eq!(
        r.contact.as_ref().map(|c| c.id.as_str()),
        Some("me/contacts/x.vcf")
    );

    // The compose window's chips (M22): who each recipient is, in one ask,
    // from the same cache (no second lookup for an address seen already).
    let asked = book.lock().unwrap().asked;
    let who_is = whom(
        &mut app,
        11,
        vec![
            format!("Elena <{}>", who.to_uppercase()),
            "nobody@x.example".into(),
        ],
    )
    .await;
    assert_eq!(who_is.len(), 2);
    assert_eq!(who_is[0].address, who.to_lowercase());
    assert_eq!(
        who_is[0].contact.as_ref().map(|c| c.name.as_str()),
        Some("Elena Rossi")
    );
    assert_eq!(who_is[1].address, "nobody@x.example");
    assert!(who_is[1].contact.is_none(), "a stranger");
    assert_eq!(book.lock().unwrap().asked, asked + 1, "only the new one");
    whom(&mut app, 12, vec!["nobody@x.example".into()]).await;
    assert_eq!(book.lock().unwrap().asked, asked + 1, "kept");

    // Add to existing, and its Undo.
    let other = rows
        .iter()
        .find(|r| r.from_addr != who)
        .map(|r| r.from_addr.clone())
        .unwrap_or_else(|| "someone@else.example".into());
    ask(
        &mut app,
        ClientMsg::PersonAddTo {
            seq: 9,
            id: "me/contacts/x.vcf".into(),
            address: other.clone(),
        },
        |m| {
            matches!(
                m,
                ServerMsg::PersonAdded {
                    seq: 9,
                    created: false,
                    ..
                }
            )
            .then_some(())
        },
    )
    .await;
    assert!(
        book.lock().unwrap().people[0]
            .2
            .contains(&other.to_lowercase())
    );
    done(
        &mut app,
        ClientMsg::PersonUndo {
            seq: 10,
            id: "me/contacts/x.vcf".into(),
            address: other.clone(),
            created: false,
        },
        10,
    )
    .await;
    assert!(
        !book.lock().unwrap().people[0]
            .2
            .contains(&other.to_lowercase())
    );
}

/// No Contacts: no card offered, rows as before, a stranger's card.
#[spectra_rt::test]
async fn without_contacts_nothing_changes() {
    let s = served(1).await;
    let dir = tempfile::tempdir().unwrap();
    let _r = start_with(
        dir.path(),
        s.config.clone(),
        Arc::new(FakeStore::default()),
        Arc::new(ContactsSocket::at(dir.path().join("none.sock"))),
    )
    .await;
    let (mut app, st) = client(dir.path(), Role::App).await;
    assert!(!st.contacts);
    state_where(&mut app, |st| {
        st.accounts.iter().all(|a| a.status == Status::Online)
    })
    .await;
    let rows = list(&mut app, 1).await;
    assert!(rows.iter().all(|r| r.contact.is_none()));
    let p = ask(
        &mut app,
        ClientMsg::Person {
            seq: 2,
            address: "Ana <Ana@x.example>".into(),
        },
        |m| match m {
            ServerMsg::Person { seq: 2, person } => Some(person),
            _ => None,
        },
    )
    .await;
    assert!(!p.known);
    assert_eq!(p.address, "ana@x.example");
    // Unanswered: left out (no stranger hint without Contacts).
    assert!(
        whom(&mut app, 4, vec!["ana@x.example".into()])
            .await
            .is_empty()
    );
    assert_ne!(
        done(
            &mut app,
            ClientMsg::PersonAdd {
                seq: 3,
                name: String::new(),
                address: "ana@x.example".into()
            },
            3
        )
        .await,
        ""
    );
}
