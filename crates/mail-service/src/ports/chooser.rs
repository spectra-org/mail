//! The desktop's file chooser (M11): which files to attach, where to save.

use std::path::PathBuf;

use spectra_mail_core::protocol::PickKind;
use spectra_rt::BoxFuture;

/// What the window asks the chooser.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    pub kind: PickKind,
    pub title: String,
    /// The suggested file name (a save).
    pub name: String,
    /// Where it starts; empty: the chooser's own choice.
    pub folder: String,
    /// The asking window's handle, or empty.
    pub parent: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Chosen {
    Paths(Vec<PathBuf>),
    Cancelled,
    /// No chooser here (no portal, or one without a FileChooser): the
    /// window shows its own dialog.
    Unavailable,
}

/// Shows the chooser and waits until it closes.
pub trait Chooser: Send + Sync {
    fn pick<'a>(&'a self, ask: &'a Ask) -> BoxFuture<'a, Result<Chosen, String>>;
}
