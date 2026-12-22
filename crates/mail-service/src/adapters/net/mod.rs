//! TCP and TLS for the IMAP and SMTP adapters: TLS from the first byte or
//! after STARTTLS; the system's roots, or one pinned certificate (Bridge's,
//! a self-signed server's), never "accept any".

mod pem;
mod pin;
mod stream;

use std::sync::Arc;
use std::time::Duration;

use futures_rustls::rustls::pki_types::ServerName;
use futures_rustls::rustls::{ClientConfig, RootCertStore};
use spectra_rt::tcp::TcpStream;

pub use pem::{pem, resolved};
pub use stream::Stream;

use crate::ports::RemoteError;

const CONNECT: Duration = Duration::from_secs(15);

#[allow(deprecated)]
fn provider() -> Arc<futures_rustls::rustls::crypto::CryptoProvider> {
    // ring: no C toolchain beyond cc (aws-lc needs cmake).
    Arc::new(futures_rustls::rustls::crypto::ring::default_provider())
}

/// The TLS settings: `pin` (PEM) is the only certificate accepted.
pub fn config(pin: Option<&str>) -> Result<Arc<ClientConfig>, RemoteError> {
    let b = ClientConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .map_err(|e| RemoteError::Tls(e.to_string()))?;
    let cfg = match pin {
        Some(pem) => b
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(pin::Pinned::new(pem, provider())?))
            .with_no_client_auth(),
        None => {
            let roots = RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
            b.with_root_certificates(roots).with_no_client_auth()
        }
    };
    Ok(Arc::new(cfg))
}

pub async fn tcp(host: &str, port: u16) -> Result<TcpStream, RemoteError> {
    match spectra_rt::time::timeout(CONNECT, TcpStream::connect((host, port))).await {
        Ok(Ok(s)) => Ok(s),
        Ok(Err(e)) => Err(RemoteError::Network(e.kind().to_string())),
        Err(_) => Err(RemoteError::Network("timed out".into())),
    }
}

/// TLS over `tcp` for `host`.
pub async fn tls(tcp: TcpStream, host: &str, pin: Option<&str>) -> Result<Stream, RemoteError> {
    let name = ServerName::try_from(host.to_string())
        .map_err(|_| RemoteError::Tls(format!("bad host {host}")))?;
    let c = futures_rustls::TlsConnector::from(config(pin)?);
    match spectra_rt::time::timeout(CONNECT, c.connect(name, tcp)).await {
        Ok(Ok(s)) => Ok(Stream::Tls(Box::new(s))),
        Ok(Err(e)) => Err(RemoteError::Tls(e.to_string())),
        Err(_) => Err(RemoteError::Network("TLS timed out".into())),
    }
}
