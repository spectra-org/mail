use super::*;
use crate::model::AccountInfo;

#[test]
fn wire_shapes() {
    let m: ClientMsg = serde_json::from_str(r#"{"type":"list","view":"unified:inbox"}"#).unwrap();
    assert_eq!(
        m,
        ClientMsg::List {
            seq: 0,
            view: "unified:inbox".into(),
            query: String::new(),
            offset: 0,
            limit: 0
        }
    );
    let s = serde_json::to_string(&ServerMsg::Done {
        seq: 3,
        error: String::new(),
    })
    .unwrap();
    assert_eq!(s, r#"{"type":"done","seq":3}"#);
}

#[test]
fn pick_shapes() {
    let m: ClientMsg = serde_json::from_str(
        r#"{"type":"pick","seq":4,"kind":"save","name":"plan.pdf","folder":"/home/me/Downloads"}"#,
    )
    .unwrap();
    assert_eq!(
        m,
        ClientMsg::Pick {
            seq: 4,
            kind: PickKind::Save,
            title: String::new(),
            name: "plan.pdf".into(),
            folder: "/home/me/Downloads".into(),
            parent: String::new(),
        }
    );
    let s = serde_json::to_string(&ServerMsg::Picked {
        seq: 4,
        paths: vec![],
        fallback: true,
    })
    .unwrap();
    assert_eq!(s, r#"{"type":"picked","seq":4,"paths":[],"fallback":true}"#);
    let s = serde_json::to_string(&ServerMsg::Picked {
        seq: 5,
        paths: vec!["/a".into()],
        fallback: false,
    })
    .unwrap();
    assert_eq!(s, r#"{"type":"picked","seq":5,"paths":["/a"]}"#);
}

#[test]
fn a_host_sees_no_address() {
    let s = State {
        accounts: vec![AccountInfo {
            name: "work".into(),
            address: "me@work.example".into(),
            identities: vec!["me@work.example".into()],
            host: "imap.work.example".into(),
            unread: 3,
            ..Default::default()
        }],
        unread: 3,
        ..Default::default()
    };
    let t = serde_json::to_string(&s.for_host()).unwrap();
    assert!(!t.contains("work.example"), "{t}");
    assert!(t.contains("\"unread\":3"));
}
