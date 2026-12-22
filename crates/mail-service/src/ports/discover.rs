//! Lookups Add account's autodetect makes (M4): Thunderbird's ISPDB, a
//! domain's own autoconfig file and RFC 6186 SRV records. Tests and checks
//! use a fake; the network one only runs in the service.

use spectra_rt::BoxFuture;

pub trait Lookup: Send + Sync {
    /// ISPDB's XML for a domain (only the domain is sent), if it has one.
    fn ispdb<'a>(&'a self, domain: &'a str) -> BoxFuture<'a, Option<String>>;
    /// `autoconfig.<domain>`'s XML, if there is one.
    fn autoconfig<'a>(&'a self, domain: &'a str) -> BoxFuture<'a, Option<String>>;
    /// SRV targets of `name` (`_imaps._tcp.example.org`), best first.
    fn srv<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Vec<(String, u16)>>;
}
