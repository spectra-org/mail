//! The Contacts app over its socket (C1; its protocol version 1): one
//! connection per question, a short wait. Mail keeps its own copy of the
//! few wire shapes it reads (apps share sockets, not crates). When nobody
//! answers and `spectra-contacts` is installed, it is started once and
//! asked again; else the answer is "no address book".

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::{Value, json};
use spectra_mail_core::paths::{CONTACTS, Env, env};
use spectra_mail_core::recipients::{Completion, Expanded, mailbox};
use spectra_rt::BoxFuture;
use spectra_rt::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, NextLine};
use spectra_rt::net::UnixStream;

use crate::ports::directory::{Directory, Heard, Looked};
use spectra_mail_core::people::Person;

const VERSION: u64 = 1;
/// How long one question may take (Mail's completion waits for it).
const WAIT: Duration = Duration::from_secs(2);
/// How long a started service has to open its socket.
const START: Duration = Duration::from_secs(3);

pub struct ContactsSocket {
    socket: Option<PathBuf>,
    /// Start the service when nobody answers (once per Mail run).
    start: bool,
    started: AtomicBool,
}

impl ContactsSocket {
    /// The user's Contacts (its socket beside Mail's), started on demand.
    pub fn session() -> Self {
        Self {
            socket: CONTACTS.socket(&env),
            start: true,
            started: AtomicBool::new(false),
        }
    }

    /// A fixed socket, never started (tests).
    pub fn at(socket: PathBuf) -> Self {
        Self {
            socket: Some(socket),
            start: false,
            started: AtomicBool::new(false),
        }
    }

    /// A connection; `start`: start the app when nobody answers (once per run).
    async fn connect(&self, may_start: bool) -> Option<UnixStream> {
        let path = self.socket.as_deref()?;
        if let Ok(s) = UnixStream::connect(path).await {
            return Some(s);
        }
        if !may_start || !self.start || self.started.swap(true, Ordering::Relaxed) || !start(&env) {
            return None;
        }
        let deadline = spectra_rt::time::Instant::now() + START;
        while spectra_rt::time::Instant::now() < deadline {
            spectra_rt::time::sleep(Duration::from_millis(100)).await;
            if let Ok(s) = UnixStream::connect(path).await {
                return Some(s);
            }
        }
        None
    }

    /// Sends `msg` (after the hellos) and returns the answer to it.
    async fn ask(&self, msg: Value) -> Option<Value> {
        let s = self.connect(true).await?;
        spectra_rt::time::timeout(WAIT, talk(s, msg, None))
            .await
            .ok()
            .flatten()
            .map(|(_, v)| v)
    }

    /// As `ask`, for a Contacts that lists `feature` in its hello (C3);
    /// also its hello. `start`: start the app when nobody answers.
    async fn ask_for(&self, feature: &str, msg: Value, start: bool) -> Option<(Value, Value)> {
        let s = self.connect(start).await?;
        spectra_rt::time::timeout(WAIT, talk(s, msg, Some(feature)))
            .await
            .ok()
            .flatten()
    }
}

fn start(env: Env) -> bool {
    let bin = CONTACTS.service_binary(env, None);
    let log = CONTACTS
        .state_dir(env)
        .map(|d| {
            let _ = std::fs::create_dir_all(&d);
            d.join("serve.log")
        })
        .unwrap_or_else(|| Path::new("/dev/null").to_path_buf());
    match CONTACTS.start_service(env, &bin, &["serve"], &log) {
        Ok(()) => true,
        Err(e) => {
            eprintln!("mail: Contacts not started ({})", e.kind());
            false
        }
    }
}

/// The hello and the answer to `msg`; `None` when the hello is of another
/// version or lacks `feature`.
async fn talk(s: UnixStream, mut msg: Value, feature: Option<&str>) -> Option<(Value, Value)> {
    let mut lines = BufReader::new(s.clone()).lines();
    let mut w = s;
    let hello: Value = serde_json::from_str(&lines.next_line().await.ok()??).ok()?;
    if hello["type"] != "hello" || hello["version"].as_u64() != Some(VERSION) {
        eprintln!("mail: Contacts speaks another protocol; not asked");
        return None;
    }
    if let Some(f) = feature
        && !has(&hello, f)
    {
        return None;
    }
    let ask = msg["type"] != "used";
    if ask {
        msg["req"] = json!("mail");
    }
    let out = format!("{}\n{}\n", json!({"type": "hello", "client": "mail"}), msg);
    w.write_all(out.as_bytes()).await.ok()?;
    if !ask {
        // Used has no answer; give it a moment to be read before closing.
        let _ = w.flush().await;
        return Some((hello, Value::Null));
    }
    while let Ok(Some(l)) = lines.next_line().await {
        let Ok(v) = serde_json::from_str::<Value>(&l) else {
            continue;
        };
        if v["req"] == "mail" || v["type"] == "error" {
            return Some((hello, v));
        }
    }
    None
}

/// Whether a Contacts hello lists `feature` (C3).
fn has(hello: &Value, feature: &str) -> bool {
    hello["features"]
        .as_array()
        .is_some_and(|f| f.iter().any(|x| x == feature))
}

fn text(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or_default().to_string()
}

fn completion(v: &Value) -> Option<Completion> {
    match v["kind"].as_str()? {
        "group" => Some(Completion {
            kind: "group".into(),
            id: text(v, "id"),
            name: text(v, "name"),
            members: v["members"].as_u64().unwrap_or(0) as u32,
            with_email: v["with_email"].as_u64().unwrap_or(0) as u32,
            ..Default::default()
        }),
        "contact" => Some(Completion {
            kind: "contact".into(),
            id: text(v, "id"),
            name: text(v, "name"),
            address: text(v, "email"),
            photo: text(v, "photo"),
            ..Default::default()
        }),
        _ => None,
    }
}

fn expanded(v: &Value) -> Expanded {
    let list = |k: &str| v[k].as_array().cloned().unwrap_or_default();
    Expanded {
        group: text(v, "group"),
        name: text(v, "name"),
        addresses: list("addresses")
            .iter()
            .filter(|a| !text(a, "email").is_empty())
            .map(|a| mailbox(&text(a, "name"), &text(a, "email")))
            .collect(),
        skipped: list("skipped").iter().map(|s| text(s, "name")).collect(),
    }
}

impl Directory for ContactsSocket {
    fn lookup<'a>(&'a self, addresses: &'a [String]) -> BoxFuture<'a, Option<Looked>> {
        Box::pin(self.lookup_all(addresses))
    }
    fn person<'a>(&'a self, id: &'a str) -> BoxFuture<'a, Option<Person>> {
        Box::pin(self.get(id))
    }
    fn create<'a>(
        &'a self,
        given: &'a str,
        family: &'a str,
        address: &'a str,
    ) -> BoxFuture<'a, Result<String, String>> {
        Box::pin(self.new_contact(given, family, address))
    }
    fn delete<'a>(&'a self, id: &'a str) -> BoxFuture<'a, Result<(), String>> {
        Box::pin(async move {
            self.write("add_address", json!({"type": "delete", "id": id}))
                .await
                .map(|_| ())
        })
    }
    fn add_address<'a>(
        &'a self,
        id: &'a str,
        address: &'a str,
    ) -> BoxFuture<'a, Result<(), String>> {
        Box::pin(async move {
            self.write(
                "add_address",
                json!({"type": "add_address", "id": id, "address": address}),
            )
            .await
            .map(|_| ())
        })
    }
    fn remove_address<'a>(
        &'a self,
        id: &'a str,
        address: &'a str,
    ) -> BoxFuture<'a, Result<(), String>> {
        Box::pin(async move {
            self.write(
                "remove_address",
                json!({"type": "remove_address", "id": id, "address": address}),
            )
            .await
            .map(|_| ())
        })
    }
    fn listen<'a>(&'a self, heard: &'a (dyn Fn(Heard) + Send + Sync)) -> BoxFuture<'a, ()> {
        Box::pin(self.hold(heard))
    }

    fn complete<'a>(
        &'a self,
        query: &'a str,
        limit: u32,
    ) -> BoxFuture<'a, Option<Vec<Completion>>> {
        Box::pin(async move {
            let v = self
                .ask(json!({"type": "complete", "query": query, "limit": limit}))
                .await?;
            let items = v["items"].as_array()?;
            Some(items.iter().filter_map(completion).collect())
        })
    }

    fn expand<'a>(&'a self, group: &'a str) -> BoxFuture<'a, Result<Expanded, String>> {
        Box::pin(async move {
            let v = self
                .ask(json!({"type": "expand", "group": group}))
                .await
                .ok_or("Contacts did not answer")?;
            match v["type"].as_str() {
                Some("expanded") => Ok(expanded(&v["expanded"])),
                _ => Err(v["error"]
                    .as_str()
                    .or(v["message"].as_str())
                    .unwrap_or("Contacts could not expand the group")
                    .to_string()),
            }
        })
    }

    fn used(&self, addresses: Vec<String>) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            if !addresses.is_empty() {
                self.ask(json!({"type": "used", "addresses": addresses}))
                    .await;
            }
        })
    }
}

mod card;

#[cfg(test)]
mod tests;
