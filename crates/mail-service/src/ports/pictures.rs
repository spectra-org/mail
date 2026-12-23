//! Remote pictures of a mail whose sender the user allowed (M9, M15): the
//! service fetches them and hands the window `data:` URLs, so the window
//! itself never touches the network. Tests use a fake.

use spectra_rt::BoxFuture;

pub trait Pictures: Send + Sync {
    /// The picture at an `https:` URL: (its MIME type, its bytes), or
    /// None (unreachable, too big, not a picture).
    fn fetch<'a>(&'a self, url: &'a str) -> BoxFuture<'a, Option<(String, Vec<u8>)>>;
}
