//! Bridge's IMAP and SMTP certificate. Bridge 3 keeps it in its own vault
//! and writes `cert.pem` only when asked: Mail asks over the control
//! (`ExportTLSCertificates`) into a folder of its own (0700, in the
//! runtime dir), reads the certificate and deletes the key Bridge writes
//! beside it at once.

use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use super::grpc::Channel;
use super::wire;

static NEXT: AtomicU32 = AtomicU32::new(0);

/// The folder's name start, for the tests' check that nothing stays.
pub const PREFIX: &str = "spectra-mail-cert.";

fn folder() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = base.join(format!("{PREFIX}{}.{n}", std::process::id()));
    std::fs::DirBuilder::new().mode(0o700).create(&dir).ok()?;
    Some(dir)
}

/// Bridge's certificate (PEM), or None (logged).
pub async fn export(ch: &Channel) -> Option<String> {
    let dir = folder()?;
    let asked: Result<wire::Empty, _> = ch
        .unary(
            "ExportTLSCertificates",
            &wire::StringValue {
                value: dir.to_string_lossy().into_owned(),
            },
        )
        .await;
    let cert = match asked {
        Ok(_) => collect(&dir).await,
        Err(e) => {
            eprintln!(
                "mail: Bridge's certificate: export refused (status {})",
                e.code
            );
            None
        }
    };
    let _ = std::fs::remove_dir(&dir);
    if cert.is_none() {
        eprintln!("mail: Bridge's certificate wasn't exported");
    }
    cert
}

/// Waits for both files (Bridge writes them after answering), keeps the
/// certificate, removes both.
async fn collect(dir: &Path) -> Option<String> {
    let (cert, key) = (dir.join("cert.pem"), dir.join("key.pem"));
    for _ in 0..50 {
        if cert.exists() && key.exists() {
            break;
        }
        spectra_rt::time::sleep(Duration::from_millis(100)).await;
    }
    // Bridge may still be writing the key: give it a moment more.
    spectra_rt::time::sleep(Duration::from_millis(100)).await;
    let pem = std::fs::read_to_string(&cert).ok();
    let _ = std::fs::remove_file(&key);
    let _ = std::fs::remove_file(&cert);
    pem.filter(|p| p.contains("BEGIN CERTIFICATE"))
}
