//! `pick`: the desktop's file chooser for the window (attach, save). The
//! window falls back to its own dialog when the desktop has none.

use spectra_mail_core::protocol::{PickKind, ServerMsg};

use super::Hub;
use crate::ports::chooser::{Ask, Chosen};

pub async fn run(hub: &Hub, seq: u64, ask: Ask) -> ServerMsg {
    let picked = |paths: Vec<String>, fallback| ServerMsg::Picked {
        seq,
        paths,
        fallback,
    };
    match hub.chooser.pick(&ask).await {
        Ok(Chosen::Paths(p)) => {
            let mut paths: Vec<String> = p.iter().map(|p| p.display().to_string()).collect();
            if ask.kind != PickKind::Open {
                paths.truncate(1);
            }
            picked(paths, false)
        }
        Ok(Chosen::Cancelled) => picked(Vec::new(), false),
        Ok(Chosen::Unavailable) => picked(Vec::new(), true),
        Err(error) => {
            eprintln!("mail: {error}");
            ServerMsg::Done { seq, error }
        }
    }
}
