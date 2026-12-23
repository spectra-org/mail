//! The chooser port on the XDG desktop portal's file chooser, through the
//! kit's `spectra-portal` (shared with Spectra Connect): whichever backend
//! the session's portal config names shows it (Spectra Files', GTK's,
//! KDE's).

use spectra_mail_core::protocol::PickKind;
use spectra_portal::{Kind, Picked, uri};
use spectra_rt::BoxFuture;
use zbus::Connection;

use crate::ports::chooser::{Ask, Chooser, Chosen};

/// The portal on the session bus, or on `address` (the tests' private bus).
#[derive(Default)]
pub struct Portal {
    pub address: Option<String>,
}

impl Chooser for Portal {
    fn pick<'a>(&'a self, ask: &'a Ask) -> BoxFuture<'a, Result<Chosen, String>> {
        Box::pin(async move {
            let conn = match &self.address {
                Some(a) => zbus::connection::Builder::address(a.as_str()).build().await,
                None => Connection::session().await,
            }
            .map_err(|e| format!("file chooser: {e}"))?;
            match spectra_portal::pick(&conn, &portal_ask(ask)).await {
                Ok(Picked::Uris(u)) => Ok(Chosen::Paths(
                    u.iter().filter_map(|u| uri::path(u)).collect(),
                )),
                Ok(Picked::Cancelled) => Ok(Chosen::Cancelled),
                Err(e) if e.unavailable() => Ok(Chosen::Unavailable),
                Err(e) => Err(e.to_string()),
            }
        })
    }
}

fn portal_ask(ask: &Ask) -> spectra_portal::Ask {
    let kind = match ask.kind {
        PickKind::Open => Kind::Open,
        PickKind::Folder => Kind::Folder,
        PickKind::Save => Kind::Save {
            name: ask.name.clone(),
        },
    };
    spectra_portal::Ask {
        kind,
        title: ask.title.clone(),
        parent: ask.parent.clone(),
        folder: ask.folder.clone(),
    }
}

#[cfg(test)]
mod tests;
