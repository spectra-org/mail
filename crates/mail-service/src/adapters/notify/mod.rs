//! New mail as a desktop notification (org.freedesktop.Notifications; in
//! Spectra the daemon, which holds it while sharing). Sender and subject
//! are in it because the user turned these notifications on (M1). Its
//! actions (open, mark read, archive) come back as `Action`s.

use std::collections::HashMap;
use std::num::NonZeroUsize;
use std::sync::Arc;

use spectra_rt::BoxFuture;
use spectra_rt::stream::StreamExt;
use zbus::message::Type as MsgType;
use zbus::{Connection, MatchRule, MessageStream};

use crate::ports::notify::{Action, NewMail, Notifier};

const NAME: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

pub struct Desktop {
    pub on_action: Arc<dyn Fn(Action) + Send + Sync>,
}

pub fn text(n: &NewMail) -> (String, String) {
    let subject = if n.subject.trim().is_empty() {
        "(no subject)"
    } else {
        n.subject.trim()
    };
    let body = match n.more {
        0 => subject.to_string(),
        m => format!("{subject}\nand {m} more"),
    };
    (n.from.clone(), body)
}

async fn show(on_action: Arc<dyn Fn(Action) + Send + Sync>, n: &NewMail) -> zbus::Result<()> {
    let conn = Connection::session().await?;
    let rule = MatchRule::builder()
        .msg_type(MsgType::Signal)
        .interface(NAME)
        .path(PATH)
        .build()?;
    let mut signals = MessageStream::for_match_rule(rule, &conn, NonZeroUsize::new(16)).await?;
    let hints: HashMap<&str, zbus::Variant<'_>> = HashMap::from([
        ("desktop-entry", zbus::Variant::from("spectra-mail")),
        ("category", zbus::Variant::from("email.arrived")),
    ]);
    let (summary, body) = text(n);
    let mut actions = vec!["default", "Open"];
    if n.more == 0 {
        actions.extend(["read", "Mark read", "archive", "Archive"]);
    }
    let reply = conn
        .call_method(
            Some(NAME),
            PATH,
            Some(NAME),
            "Notify",
            &(
                "Mail",
                0u32,
                "mail-unread",
                summary.as_str(),
                body.as_str(),
                actions,
                hints,
                -1i32,
            ),
        )
        .await?;
    let id: u32 = reply.body().deserialize()?;
    while let Some(Ok(m)) = signals.next().await {
        match m
            .header()
            .member()
            .map(|n| n.as_str().to_owned())
            .as_deref()
        {
            Some("ActionInvoked") => {
                if let Ok((got, key)) = m.body().deserialize::<(u32, String)>()
                    && got == id
                {
                    let mid = n.id.clone();
                    on_action(match key.as_str() {
                        "read" => Action::Read(mid),
                        "archive" => Action::Archive(mid),
                        _ => Action::Open(mid),
                    });
                    return Ok(());
                }
            }
            Some("NotificationClosed")
                if m.body()
                    .deserialize::<(u32, u32)>()
                    .is_ok_and(|(got, _)| got == id) =>
            {
                return Ok(());
            }
            _ => {}
        }
    }
    Ok(())
}

impl Notifier for Desktop {
    fn notify<'a>(&'a self, n: &'a NewMail) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            if let Err(e) = show(self.on_action.clone(), n).await {
                eprintln!("mail: no notification ({e})");
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_and_body() {
        let n = NewMail {
            account: "work".into(),
            id: "1".into(),
            from: "Ada".into(),
            subject: " ".into(),
            more: 2,
        };
        assert_eq!(text(&n), ("Ada".into(), "(no subject)\nand 2 more".into()));
    }
}
