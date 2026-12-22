//! A self-signed certificate for 127.0.0.1 and localhost, like Bridge's.

use std::sync::Arc;

use futures_rustls::rustls::ServerConfig;
use futures_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};

pub struct Cert {
    pub pem: String,
    pub der: Vec<u8>,
    key: Vec<u8>,
}

impl Cert {
    pub fn self_signed() -> Cert {
        let ck = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into(), "localhost".into()])
            .expect("cert");
        Cert {
            pem: ck.cert.pem(),
            der: ck.cert.der().to_vec(),
            key: ck.signing_key.serialize_der(),
        }
    }

    /// The same, offering HTTP/2 (ALPN h2), for the fake Bridge control.
    pub fn acceptor_h2(&self) -> futures_rustls::TlsAcceptor {
        let mut cfg = (*self.server_config()).clone();
        cfg.alpn_protocols = vec![b"h2".to_vec()];
        futures_rustls::TlsAcceptor::from(Arc::new(cfg))
    }

    pub fn acceptor(&self) -> futures_rustls::TlsAcceptor {
        futures_rustls::TlsAcceptor::from(self.server_config())
    }

    fn server_config(&self) -> Arc<ServerConfig> {
        // ring: no C toolchain beyond cc (aws-lc needs cmake); its post-quantum
        // gap does not matter for a fake on 127.0.0.1.
        #[allow(deprecated)]
        let provider = Arc::new(futures_rustls::rustls::crypto::ring::default_provider());
        let cfg = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .expect("versions")
            .with_no_client_auth()
            .with_single_cert(
                vec![CertificateDer::from(self.der.clone())],
                PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(self.key.clone())),
            )
            .expect("server config");
        Arc::new(cfg)
    }
}
