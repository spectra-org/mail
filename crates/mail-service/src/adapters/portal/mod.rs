//! The file chooser through the XDG desktop portal
//! (`org.freedesktop.portal.FileChooser`): whichever backend the session's
//! portal config names shows it (Spectra Files', GTK's, KDE's). The answer
//! comes as the Request object's `Response` signal, not as the call's
//! reply. The call as Spectra Connect makes it.

mod uri;

use std::collections::HashMap;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicU64, Ordering};

use spectra_mail_core::protocol::PickKind;
use spectra_rt::BoxFuture;
use spectra_rt::stream::StreamExt;
use zbus::message::Type as MsgType;
use zbus::{Connection, MatchRule, MessageStream};
use zbus::{OwnedObjectPath, OwnedVariant, Variant};

use crate::ports::chooser::{Ask, Chooser, Chosen};

pub const NAME: &str = "org.freedesktop.portal.Desktop";
pub const PATH: &str = "/org/freedesktop/portal/desktop";
pub const CHOOSER: &str = "org.freedesktop.portal.FileChooser";
pub const REQUEST: &str = "org.freedesktop.portal.Request";

/// The portal on the session bus, or on `address` (the tests' private bus).
#[derive(Default)]
pub struct Portal {
    pub address: Option<String>,
}

impl Chooser for Portal {
    fn pick<'a>(&'a self, ask: &'a Ask) -> BoxFuture<'a, Result<Chosen, String>> {
        Box::pin(async move {
            let conn = match &self.address {
                Some(a) => zbus::connection::Builder::address(a.as_str())
                    .build()
                    .await
                    .map_err(why)?,
                None => Connection::session().await.map_err(why)?,
            };
            match pick(&conn, ask).await {
                Err(Failed::Unavailable) => Ok(Chosen::Unavailable),
                Err(Failed::Other(e)) => Err(e),
                Ok(c) => Ok(c),
            }
        })
    }
}

enum Failed {
    Unavailable,
    Other(String),
}

fn why(e: zbus::Error) -> String {
    format!("file chooser: {e}")
}

/// No portal on the bus, or one without a FileChooser: by the D-Bus
/// error's name, whichever zbus error carries it.
fn failed(e: zbus::Error) -> Failed {
    let s = e.to_string();
    let none = [
        "ServiceUnknown",
        "NameHasNoOwner",
        "UnknownMethod",
        "UnknownInterface",
        "UnknownObject",
    ];
    if none
        .iter()
        .any(|n| s.contains(&format!("org.freedesktop.DBus.Error.{n}")))
    {
        Failed::Unavailable
    } else {
        Failed::Other(why(e))
    }
}

/// The Request object a call with `token` gets (the portal's documented
/// path), so the `Response` is listened for before the call is made.
pub fn request_path(unique_name: &str, token: &str) -> String {
    let sender = unique_name.trim_start_matches(':').replace('.', "_");
    format!("{PATH}/request/{sender}/{token}")
}

fn token() -> String {
    static N: AtomicU64 = AtomicU64::new(0);
    format!(
        "spectra_mail_{}_{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    )
}

async fn responses(conn: &Connection, path: &str) -> zbus::Result<MessageStream> {
    let rule = MatchRule::builder()
        .msg_type(MsgType::Signal)
        .interface(REQUEST)
        .member("Response")
        .path(path.to_owned())
        .build()?;
    MessageStream::for_match_rule(rule, conn, NonZeroUsize::new(4)).await
}

/// A path as the portal takes it: bytes ending in a NUL.
fn bytes(path: &str) -> Vec<u8> {
    let mut b = path.as_bytes().to_vec();
    b.push(0);
    b
}

/// The method and its options for `ask`.
pub fn call(ask: &Ask, token: &str) -> (&'static str, HashMap<&'static str, Variant<'static>>) {
    let mut o: HashMap<&str, Variant> = HashMap::new();
    o.insert("handle_token", Variant::from(token.to_owned()));
    o.insert("modal", Variant::from(true));
    if !ask.folder.is_empty() {
        o.insert("current_folder", Variant::from(bytes(&ask.folder)));
    }
    let method = match ask.kind {
        PickKind::Open => {
            o.insert("multiple", Variant::from(true));
            "OpenFile"
        }
        PickKind::Folder => {
            o.insert("directory", Variant::from(true));
            "OpenFile"
        }
        PickKind::Save => {
            if !ask.name.is_empty() {
                o.insert("current_name", Variant::from(ask.name.clone()));
            }
            "SaveFile"
        }
    };
    (method, o)
}

async fn pick(conn: &Connection, ask: &Ask) -> Result<Chosen, Failed> {
    let token = token();
    let me = conn
        .unique_name()
        .ok_or(Failed::Other(
            "file chooser: no unique name on the bus".into(),
        ))?
        .to_string();
    let path = request_path(&me, &token);
    let mut stream = responses(conn, &path).await.map_err(failed)?;
    let (method, opts) = call(ask, &token);
    let reply = conn
        .call_method(
            Some(NAME),
            PATH,
            Some(CHOOSER),
            method,
            &(ask.parent.as_str(), ask.title.as_str(), opts),
        )
        .await
        .map_err(failed)?;
    let handle: OwnedObjectPath = reply.body().deserialize().map_err(failed)?;
    // An old portal ignores the token: its own path, listened for now.
    if handle.as_str() != path {
        stream = responses(conn, handle.as_str()).await.map_err(failed)?;
    }
    let m = stream
        .next()
        .await
        .ok_or(Failed::Other("file chooser: the portal went away".into()))?
        .map_err(failed)?;
    let (code, results): (u32, HashMap<String, OwnedVariant>) =
        m.body().deserialize().map_err(failed)?;
    match code {
        0 => {
            let uris = results
                .get("uris")
                .and_then(|v| v.try_clone().ok())
                .and_then(|v| Vec::<String>::try_from(v).ok())
                .unwrap_or_default();
            Ok(Chosen::Paths(
                uris.iter().filter_map(|u| uri::path(u)).collect(),
            ))
        }
        1 => Ok(Chosen::Cancelled),
        _ => Err(Failed::Other("the file chooser failed".into())),
    }
}

#[cfg(test)]
pub mod fake;
#[cfg(test)]
mod tests;
