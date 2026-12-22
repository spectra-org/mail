use std::collections::HashMap;

use spectra_mail_core::config::Security;
use spectra_rt::BoxFuture;

use super::discover;
use crate::ports::discover::Lookup;

/// No network: answers from these maps only.
#[derive(Default)]
struct FakeLookup {
    ispdb: HashMap<String, String>,
    srv: HashMap<String, Vec<(String, u16)>>,
}

impl Lookup for FakeLookup {
    fn ispdb<'a>(&'a self, d: &'a str) -> BoxFuture<'a, Option<String>> {
        Box::pin(async move { self.ispdb.get(d).cloned() })
    }
    fn autoconfig<'a>(&'a self, _d: &'a str) -> BoxFuture<'a, Option<String>> {
        Box::pin(async { None })
    }
    fn srv<'a>(&'a self, n: &'a str) -> BoxFuture<'a, Vec<(String, u16)>> {
        Box::pin(async move { self.srv.get(n).cloned().unwrap_or_default() })
    }
}

const ISPDB: &str = r#"<?xml version="1.0"?>
<clientConfig version="1.1"><emailProvider id="example.net">
<incomingServer type="pop3"><hostname>pop.example.net</hostname><port>995</port><socketType>SSL</socketType></incomingServer>
<incomingServer type="imap"><hostname>imap.example.net</hostname><port>993</port><socketType>SSL</socketType><username>%EMAILLOCALPART%</username></incomingServer>
<outgoingServer type="smtp"><hostname>smtp.example.net</hostname><port>587</port><socketType>STARTTLS</socketType><username>%EMAILLOCALPART%</username></outgoingServer>
</emailProvider></clientConfig>"#;

#[spectra_rt::test]
async fn known_then_ispdb_then_srv_then_a_guess() {
    let mut l = FakeLookup::default();
    let p = discover("sam@proton.me", &l, true).await.unwrap();
    assert_eq!(
        (p.kind.as_str(), p.needs.as_slice()),
        ("proton", ["bridge_password".to_string()].as_slice())
    );
    assert_eq!(
        discover("sam@gmail.com", &l, true).await.unwrap().provider,
        "Gmail"
    );
    l.ispdb.insert("example.net".into(), ISPDB.into());
    let f = discover("sam@example.net", &l, true).await.unwrap();
    assert_eq!((f.source.as_str(), f.username.as_str()), ("ispdb", "sam"));
    assert_eq!(f.imap.unwrap().host, "imap.example.net");
    assert_eq!(f.smtp.unwrap().security, Security::Starttls);
    // The setting off: ISPDB is not asked.
    assert_eq!(
        discover("sam@example.net", &l, false).await.unwrap().source,
        "guess"
    );
    l.srv.insert(
        "_imaps._tcp.example.org".into(),
        vec![("mx.example.org".into(), 993)],
    );
    l.srv.insert(
        "_submission._tcp.example.org".into(),
        vec![("mx.example.org".into(), 587)],
    );
    let s = discover("sam@example.org", &l, true).await.unwrap();
    assert_eq!(s.source, "srv");
    assert_eq!(s.smtp.unwrap().security, Security::Starttls);
    let g = discover("sam@nowhere.example", &l, true).await.unwrap();
    assert!(g.needs.contains(&"servers".to_string()));
    assert!(discover("not an address", &l, true).await.is_none());
}
