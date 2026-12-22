//! A group of Contacts (CG3) through the service: completion offers it
//! before the seen addresses, `expand` names who has no address, and a mail
//! to it reaches its members (less the one dropped) in Bcc, then Contacts
//! hears whom it went to.

use std::sync::Arc;

use spectra_mail_core::model::{Draft, Status};
use spectra_mail_core::protocol::{ClientMsg, Role, ServerMsg};
use spectra_mail_core::recipients::GroupRecipient;
use spectra_secret::FakeStore;

use super::harness::*;

#[spectra_rt::test]
async fn a_mail_to_a_group_goes_to_its_members_in_bcc() {
    let s = served(2).await;
    let dir = tempfile::tempdir().unwrap();
    let _r = start(dir.path(), s.config.clone(), Arc::new(FakeStore::default())).await;
    let (mut app, _) = client(dir.path(), Role::App).await;
    state_where(&mut app, |st| {
        st.accounts.iter().any(|a| a.status == Status::Online) && st.compose.group_bcc
    })
    .await;

    let items = ask(
        &mut app,
        ClientMsg::Complete {
            seq: 1,
            query: "fam".into(),
        },
        |m| match m {
            ServerMsg::Completions { seq: 1, items } => Some(items),
            _ => None,
        },
    )
    .await;
    assert_eq!(items[0].kind, "group");
    assert_eq!(items[0].name, "Family");

    let e = ask(
        &mut app,
        ClientMsg::Expand {
            seq: 2,
            group: items[0].id.clone(),
        },
        |m| match m {
            ServerMsg::Expanded { seq: 2, expanded } => Some(expanded),
            _ => None,
        },
    )
    .await;
    assert_eq!(e.skipped, vec!["Oma"]);
    assert_eq!(
        done(
            &mut app,
            ClientMsg::Expand {
                seq: 3,
                group: "x".into()
            },
            3
        )
        .await,
        "no such group"
    );

    let mail = Draft {
        account: "work".into(),
        to: vec!["boss@else.example".into()],
        subject: "Sunday".into(),
        text: "Lunch at ours.".into(),
        groups: vec![GroupRecipient {
            id: items[0].id.clone(),
            name: "Family".into(),
            field: "to".into(),
            bcc: true,
            members: e.addresses.clone(),
            dropped: vec!["maya@family.example".into()],
        }],
        ..Default::default()
    };
    assert_eq!(
        done(
            &mut app,
            ClientMsg::Send {
                seq: 4,
                draft: mail
            },
            4
        )
        .await,
        ""
    );
    let w = s.work.clone();
    until("sent", || w.store.lock().unwrap().sent.len() == 1).await;
    let (_, rcpt, raw) = w.store.lock().unwrap().sent[0].clone();
    assert_eq!(rcpt, vec!["boss@else.example", "ana@family.example"]);
    let raw = String::from_utf8_lossy(&raw).into_owned();
    assert!(
        raw.contains("To: <boss@else.example>") || raw.contains("To: boss@else.example"),
        "{raw}"
    );
    assert!(
        !raw.contains("ana@family.example"),
        "Bcc stays out of the headers: {raw}"
    );
    until("Contacts heard", || {
        USED.lock()
            .unwrap()
            .iter()
            .any(|a| a == "ana@family.example")
    })
    .await;
}
