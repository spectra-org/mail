use super::*;
use spectra_rt::net::UnixListener;

/// A Contacts socket that answers like the real one and records what
/// it was sent.
async fn fake(
    dir: &Path,
    version: u32,
) -> (
    ContactsSocket,
    spectra_rt::sync::mpsc::UnboundedReceiver<Value>,
) {
    let path = dir.join("contacts.sock");
    let l = UnixListener::bind(&path).unwrap();
    let (tx, rx) = spectra_rt::sync::mpsc::unbounded_channel();
    spectra_rt::spawn(async move {
        while let Ok((s, _)) = l.accept().await {
            let tx = tx.clone();
            spectra_rt::spawn(async move {
                let mut w = s.clone();
                let hello = json!({"type": "hello", "version": version, "pid": 1});
                let state = json!({"type": "state", "contacts": {}});
                w.write_all(format!("{hello}\n{state}\n").as_bytes())
                    .await
                    .unwrap();
                let mut lines = BufReader::new(s).lines();
                while let Ok(Some(l)) = lines.next_line().await {
                    let v: Value = serde_json::from_str(&l).unwrap();
                    let _ = tx.send(v.clone());
                    let req = v["req"].clone();
                    let answer = match v["type"].as_str().unwrap() {
                        "complete" => json!({"type": "completions", "req": req, "items": [
                            {"kind": "group", "id": "cat:me/contacts:Family", "name": "Family", "book": "me/contacts", "members": 5, "with_email": 4},
                            {"kind": "contact", "id": "me/contacts/ana.vcf", "name": "Ana Weiss", "email": "ana@example.org", "book": "me/contacts", "photo": "/cache/ana.png"}
                        ]}),
                        "expand" if v["group"] == "cat:me/contacts:Family" => {
                            json!({"type": "expanded", "req": req, "expanded": {
                                "group": "cat:me/contacts:Family", "name": "Family",
                                "addresses": [{"id": "a", "name": "Ana Weiss", "email": "ana@example.org"}, {"id": "t", "name": "", "email": "tomas@example.com"}],
                                "skipped": [{"id": "o", "name": "Oma Lindqvist", "reason": "no_email"}]
                            }})
                        }
                        "expand" => {
                            json!({"type": "contacts_done", "req": req, "ok": false, "error": "no such group"})
                        }
                        _ => continue,
                    };
                    w.write_all(format!("{answer}\n").as_bytes()).await.unwrap();
                }
            });
        }
    });
    (ContactsSocket::at(path), rx)
}

#[spectra_rt::test]
async fn completes_and_expands_a_group() {
    let dir = tempfile::tempdir().unwrap();
    let (c, mut seen) = fake(dir.path(), 1).await;
    let items = c.complete("fa", 8).await.unwrap();
    assert_eq!(items[0].kind, "group");
    assert_eq!((items[0].members, items[0].with_email), (5, 4));
    assert_eq!(items[1].mailbox(), "Ana Weiss <ana@example.org>");
    assert_eq!(items[1].photo, "/cache/ana.png");
    assert_eq!(items[0].photo, "");
    assert_eq!(seen.recv().await.unwrap()["client"], "mail");
    assert_eq!(seen.recv().await.unwrap()["limit"], 8);

    let e = c.expand("cat:me/contacts:Family").await.unwrap();
    assert_eq!(
        e.addresses,
        vec!["Ana Weiss <ana@example.org>", "tomas@example.com"]
    );
    assert_eq!(e.skipped, vec!["Oma Lindqvist"]);
    assert_eq!(c.expand("nope").await.unwrap_err(), "no such group");
}

#[spectra_rt::test]
async fn reports_used_addresses() {
    let dir = tempfile::tempdir().unwrap();
    let (c, mut seen) = fake(dir.path(), 1).await;
    c.used(vec!["ana@example.org".into()]).await;
    seen.recv().await.unwrap();
    let v = seen.recv().await.unwrap();
    assert_eq!(v["type"], "used");
    assert_eq!(v["addresses"][0], "ana@example.org");
}

#[spectra_rt::test]
async fn nobody_there_or_another_version_is_no_answer() {
    let dir = tempfile::tempdir().unwrap();
    assert!(
        ContactsSocket::at(dir.path().join("none"))
            .complete("fa", 8)
            .await
            .is_none()
    );
    let (c, _) = fake(dir.path(), 2).await;
    assert!(c.complete("fa", 8).await.is_none());
    assert!(c.expand("cat:me/contacts:Family").await.is_err());
}

/// A Contacts without C3's features: no lookups, no card, completion as before.
#[spectra_rt::test]
async fn an_older_contacts_is_not_asked_for_the_card() {
    let dir = tempfile::tempdir().unwrap();
    let (c, mut seen) = fake(dir.path(), 1).await;
    assert!(c.lookup(&["ana@example.org".into()]).await.is_none());
    assert!(c.person("me/contacts/ana.vcf").await.is_none());
    assert!(c.add_address("a", "b@c.d").await.is_err());
    assert!(c.create("Ana", "", "ana@example.org").await.is_err());
    assert!(seen.try_recv().is_err(), "nothing was sent");
    assert!(c.complete("fa", 8).await.is_some());
    let heard = std::sync::Mutex::new(Vec::new());
    c.listen(&|h| heard.lock().unwrap().push(h)).await;
    let h = heard.lock().unwrap().clone();
    assert_eq!(
        h.first(),
        Some(&crate::ports::directory::Heard::Hello {
            pid: 1,
            card: false
        })
    );
}
