//! Sender: hands a raw message to the provider for delivery.

use spectra_rt::BoxFuture;

use super::Result;

pub trait Sender: Send + Sync {
    fn send<'a>(
        &'a self,
        from: &'a str,
        rcpt: &'a [String],
        raw: &'a [u8],
    ) -> BoxFuture<'a, Result<()>>;
}
