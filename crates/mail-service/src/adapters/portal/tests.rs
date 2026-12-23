//! The port on the kit's fake portal on a private bus: the asks as the
//! portal gets them, URIs as paths, cancel, failure and no portal.

use std::path::PathBuf;

use spectra_mail_core::protocol::PickKind;
use spectra_portal::fake::{Answer, Asked, FakePortal, private_bus};

use super::Portal;
use crate::ports::chooser::{Ask, Chooser, Chosen};

macro_rules! bus_or_skip {
    () => {
        match private_bus() {
            Some(b) => b,
            None => {
                eprintln!("no dbus-daemon on PATH: skipped");
                return;
            }
        }
    };
}

fn ask(kind: PickKind, title: &str, name: &str, folder: &str) -> Ask {
    Ask {
        kind,
        title: title.into(),
        name: name.into(),
        folder: folder.into(),
        parent: String::new(),
    }
}

#[spectra_rt::test]
async fn files_to_attach_and_where_to_save() {
    let bus = bus_or_skip!();
    let portal = Portal {
        address: Some(bus.address.clone()),
    };
    let fake = FakePortal::start(
        &bus.address,
        Answer::Uris(vec![
            "file:///home/me/a%20b.jpg".into(),
            "file:///home/me/c.pdf".into(),
            "https://example.org/x".into(),
        ]),
    )
    .await;
    let open = ask(PickKind::Open, "Attach files", "", "/home/me");
    assert_eq!(
        portal.pick(&open).await,
        Ok(Chosen::Paths(vec![
            PathBuf::from("/home/me/a b.jpg"),
            PathBuf::from("/home/me/c.pdf")
        ]))
    );
    fake.answer(Answer::Uris(vec!["file:///dl/plan%20v2.pdf".into()]));
    let save = ask(PickKind::Save, "Save attachment", "plan v2.pdf", "/dl");
    assert_eq!(
        portal.pick(&save).await,
        Ok(Chosen::Paths(vec![PathBuf::from("/dl/plan v2.pdf")]))
    );
    let folder = ask(PickKind::Folder, "Save all", "", "");
    fake.answer(Answer::Uris(vec!["file:///dl".into()]));
    assert_eq!(
        portal.pick(&folder).await,
        Ok(Chosen::Paths(vec![PathBuf::from("/dl")]))
    );
    assert_eq!(
        fake.asked(),
        [
            Asked {
                method: "OpenFile".into(),
                title: "Attach files".into(),
                multiple: true,
                folder: "/home/me".into(),
                ..Default::default()
            },
            Asked {
                method: "SaveFile".into(),
                title: "Save attachment".into(),
                name: "plan v2.pdf".into(),
                folder: "/dl".into(),
                ..Default::default()
            },
            Asked {
                method: "OpenFile".into(),
                title: "Save all".into(),
                directory: true,
                ..Default::default()
            },
        ]
    );
}

#[spectra_rt::test]
async fn a_cancel_a_failure_and_no_portal() {
    let bus = bus_or_skip!();
    let portal = Portal {
        address: Some(bus.address.clone()),
    };
    let open = ask(PickKind::Open, "Attach files", "", "");
    assert_eq!(portal.pick(&open).await, Ok(Chosen::Unavailable));
    let fake = FakePortal::start(&bus.address, Answer::Cancel).await;
    assert_eq!(portal.pick(&open).await, Ok(Chosen::Cancelled));
    fake.answer(Answer::Fail);
    assert!(portal.pick(&open).await.is_err());
}
