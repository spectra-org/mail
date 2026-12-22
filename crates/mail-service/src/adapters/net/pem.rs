//! A `tls_cert` setting: PEM text, or a path to a PEM file (`~/` allowed).

pub fn pem(spec: &str) -> Option<String> {
    let s = spec.trim();
    if s.is_empty() {
        return None;
    }
    if s.starts_with("-----BEGIN") {
        return Some(s.to_string());
    }
    let path = match s.strip_prefix("~/") {
        Some(rest) => std::path::PathBuf::from(std::env::var_os("HOME")?).join(rest),
        None => s.into(),
    };
    std::fs::read_to_string(path)
        .ok()
        .filter(|t| t.contains("-----BEGIN"))
}

/// The account with its certificate read in (PEM text); an unreadable
/// path stays as it is (the TLS step then says so).
pub fn resolved(
    a: &spectra_mail_core::config::AccountConfig,
) -> spectra_mail_core::config::AccountConfig {
    let mut a = a.clone();
    if let Some(p) = a.tls_cert.as_deref().and_then(pem) {
        a.tls_cert = Some(p);
    }
    a
}
