//! What the mail service and its clients share: wire types, config, the
//! socket protocol, paths and how the service is started. The mail domain,
//! the providers and the store are the service's.

pub mod config;
pub mod launch;
pub mod model;
pub mod paths;
pub mod people;
pub mod protocol;
pub mod recipients;

pub use config::Config;
