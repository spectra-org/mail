//! M19 on Contacts' socket (its C3, announced in the hello's `features`):
//! who a sender is (`lookup`), a contact whole (`get`), Add to contacts
//! and its Undo, and the held connection that hears `changed`.

use serde_json::{Value, json};
use spectra_mail_core::people::{Person, PersonAddress};
use spectra_rt::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, NextLine};

use super::{ContactsSocket, VERSION, has, text};
use crate::ports::directory::{Heard, Known, Looked};

/// Contacts answers at most this many addresses per `lookup`.
const BATCH: usize = 200;

fn pid(hello: &Value) -> u32 {
    hello["pid"].as_u64().unwrap_or(0) as u32
}

impl ContactsSocket {
    /// Every address, in batches; `None` when Contacts does not answer.
    pub(super) async fn lookup_all(&self, addresses: &[String]) -> Option<Looked> {
        let mut out = Looked::default();
        for chunk in addresses.chunks(BATCH) {
            let (hello, v) = self
                .ask_for(
                    "lookup",
                    json!({"type": "lookup", "addresses": chunk}),
                    false,
                )
                .await?;
            if v["type"] != "found" {
                return None;
            }
            out.pid = pid(&hello);
            out.known
                .extend(v["items"].as_array()?.iter().map(|i| Known {
                    address: text(i, "address").to_lowercase(),
                    id: text(i, "id"),
                    name: text(i, "name"),
                    photo: text(i, "photo"),
                }));
        }
        Some(out)
    }

    pub(super) async fn get(&self, id: &str) -> Option<Person> {
        let (_, v) = self
            .ask_for("lookup", json!({"type": "get", "id": id}), false)
            .await?;
        let c = v.get("contact").filter(|c| c.is_object())?;
        Some(Person {
            known: true,
            id: text(c, "id"),
            name: text(c, "name"),
            company: text(c, "org"),
            title: text(c, "title"),
            photo: text(c, "photo"),
            book: text(c, "book"),
            writable: c["writable"].as_bool().unwrap_or(false),
            emails: c["emails"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|e| PersonAddress {
                            value: text(e, "value"),
                            kinds: e["kinds"]
                                .as_array()
                                .map(|k| {
                                    k.iter()
                                        .filter_map(|x| x.as_str().map(String::from))
                                        .collect()
                                })
                                .unwrap_or_default(),
                        })
                        .collect()
                })
                .unwrap_or_default(),
            ..Default::default()
        })
    }

    /// A write answered by `saved`: the saved id, or the error kind.
    pub(super) async fn write(&self, feature: &str, msg: Value) -> Result<Option<String>, String> {
        let (_, v) = self
            .ask_for(feature, msg, false)
            .await
            .ok_or("Contacts did not answer")?;
        match (v["type"].as_str(), v["ok"].as_bool()) {
            (Some("saved"), Some(true)) => Ok(v["id"].as_str().map(String::from)),
            _ => Err(v["error"]
                .as_str()
                .or(v["message"].as_str())
                .unwrap_or("Contacts refused it")
                .to_string()),
        }
    }

    pub(super) async fn new_contact(
        &self,
        given: &str,
        family: &str,
        address: &str,
    ) -> Result<String, String> {
        // Contacts needs a name: the address's local part when the header had none.
        let given = if given.trim().is_empty() && family.trim().is_empty() {
            address.split('@').next().unwrap_or(address)
        } else {
            given
        };
        let msg = json!({"type": "save", "contact": {
            "given": given, "family": family,
            "emails": [{"value": address, "kinds": [], "pref": false}],
        }});
        self.write("default_book", msg)
            .await?
            .ok_or_else(|| "Contacts gave no id".to_string())
    }

    /// One connection, held until it closes: its hello, then each `changed`.
    pub(super) async fn hold(&self, heard: &(dyn Fn(Heard) + Send + Sync)) {
        let Some(s) = self.connect(true).await else {
            return;
        };
        let mut lines = BufReader::new(s.clone()).lines();
        let mut w = s;
        let Ok(Some(first)) = lines.next_line().await else {
            return;
        };
        let Ok(hello) = serde_json::from_str::<Value>(&first) else {
            return;
        };
        let ok = hello["type"] == "hello" && hello["version"].as_u64() == Some(VERSION);
        let card = ok && has(&hello, "lookup") && has(&hello, "add_address");
        heard(Heard::Hello {
            pid: pid(&hello),
            card,
        });
        // One too old has nothing to tell the card.
        if !card {
            return;
        }
        let me = format!("{}\n", json!({"type": "hello", "client": "mail"}));
        if w.write_all(me.as_bytes()).await.is_err() {
            return;
        }
        while let Ok(Some(l)) = lines.next_line().await {
            if serde_json::from_str::<Value>(&l).is_ok_and(|v| v["type"] == "changed") {
                heard(Heard::Changed);
            }
        }
    }
}
