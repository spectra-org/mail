//! The network Pictures (M15): an allowed mail's remote pictures over
//! HTTPS, at most `MAX` bytes each, only `image/*`. Only the service uses
//! it, and only for a sender the user allowed; tests pass a fake.

use std::io::Read;
use std::time::Duration;

use spectra_rt::BoxFuture;

use crate::ports::pictures::Pictures;

pub struct NetPictures;

/// A mail's picture is rarely over a few hundred KB.
const MAX: u64 = 5 * 1024 * 1024;

fn get(url: &str) -> Option<(String, Vec<u8>)> {
    #[allow(deprecated)]
    let _ = futures_rustls::rustls::crypto::ring::default_provider().install_default();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .https_only(true)
        .build()
        .into();
    let mut r = agent.get(url).call().ok()?;
    let mime = r
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .map(|v| {
            v.split(';')
                .next()
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase()
        })
        .filter(|m| m.starts_with("image/"))?;
    let mut bytes = Vec::new();
    r.body_mut()
        .as_reader()
        .take(MAX + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() as u64 <= MAX).then_some((mime, bytes))
}

impl Pictures for NetPictures {
    fn fetch<'a>(&'a self, url: &'a str) -> BoxFuture<'a, Option<(String, Vec<u8>)>> {
        let u = url.to_string();
        Box::pin(async move {
            if !u.starts_with("https://") {
                return None;
            }
            spectra_rt::spawn_blocking(move || get(&u))
                .await
                .ok()
                .flatten()
        })
    }
}
