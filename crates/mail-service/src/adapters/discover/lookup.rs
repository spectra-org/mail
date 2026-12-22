//! The network Lookup the service uses (HTTPS for the XML files, DNS for
//! SRV). Tests and checks never use it: they pass a fake.

use std::time::Duration;

use spectra_rt::BoxFuture;

use crate::ports::discover::Lookup;

pub struct NetLookup;

fn get(url: String) -> Option<String> {
    #[allow(deprecated)]
    let _ = futures_rustls::rustls::crypto::ring::default_provider().install_default();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(8)))
        .https_only(true)
        .build()
        .into();
    let mut r = agent.get(&url).call().ok()?;
    r.body_mut().read_to_string().ok()
}

fn domain_ok(d: &str) -> bool {
    !d.is_empty()
        && d.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
}

impl Lookup for NetLookup {
    fn ispdb<'a>(&'a self, domain: &'a str) -> BoxFuture<'a, Option<String>> {
        let d = domain.to_string();
        Box::pin(async move {
            if !domain_ok(&d) {
                return None;
            }
            spectra_rt::spawn_blocking(move || {
                get(format!("https://autoconfig.thunderbird.net/v1.1/{d}"))
            })
            .await
            .ok()
            .flatten()
        })
    }

    fn autoconfig<'a>(&'a self, domain: &'a str) -> BoxFuture<'a, Option<String>> {
        let d = domain.to_string();
        Box::pin(async move {
            if !domain_ok(&d) {
                return None;
            }
            spectra_rt::spawn_blocking(move || {
                get(format!("https://autoconfig.{d}/mail/config-v1.1.xml"))
            })
            .await
            .ok()
            .flatten()
        })
    }

    fn srv<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Vec<(String, u16)>> {
        let n = name.to_string();
        Box::pin(async move {
            spectra_rt::spawn_blocking(move || super::dns::srv(&n))
                .await
                .unwrap_or_default()
        })
    }
}
