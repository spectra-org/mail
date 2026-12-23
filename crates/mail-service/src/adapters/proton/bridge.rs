//! Finding Bridge, and running it when asked (`bridge = "run"`): never a
//! second one beside a Bridge that answers. The home-manager unit
//! `spectra-mail-bridge` is started when it is there, else Bridge runs as
//! our child (restarted when it died, stopped when the service stops).

use std::sync::Mutex;
use std::time::Duration;

use spectra_rt::io::AsyncReadExt;
use spectra_rt::process::{Child, Command, Stdio};

pub const UNIT: &str = "spectra-mail-bridge.service";

/// Something on 127.0.0.1:`port` greets like an IMAP server.
pub async fn answers(port: u16) -> bool {
    let Ok(Ok(mut s)) = spectra_rt::time::timeout(
        Duration::from_secs(2),
        spectra_rt::tcp::TcpStream::connect(("127.0.0.1", port)),
    )
    .await
    else {
        return false;
    };
    let mut buf = [0u8; 4];
    matches!(
        spectra_rt::time::timeout(Duration::from_secs(3), s.read_exact(&mut buf)).await,
        Ok(Ok(())) if &buf == b"* OK"
    )
}

/// Bridge opens its IMAP port only once it has a user: right after the
/// first sign-in it may take a moment.
pub async fn answers_soon(port: u16) -> bool {
    for i in 0..20 {
        if answers(port).await {
            return true;
        }
        if i < 19 {
            spectra_rt::time::sleep(Duration::from_millis(500)).await;
        }
    }
    false
}

pub struct Runner {
    child: Mutex<Option<Child>>,
}

pub static RUNNER: Runner = Runner {
    child: Mutex::new(None),
};

fn unit_installed() -> bool {
    std::process::Command::new("systemctl")
        .args(["--user", "cat", UNIT])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

impl Runner {
    /// Bridge answers on `port` afterwards, or why not. `categories`: our
    /// Bridge serves Proton's categories (Mail's patch, M24 CS2; the unit
    /// gets the variable from the Nix module).
    pub async fn ensure(&self, command: &str, port: u16, categories: bool) -> Result<(), String> {
        if answers(port).await {
            return Ok(());
        }
        let running = self
            .child
            .lock()
            .unwrap()
            .as_mut()
            .is_some_and(|c| c.try_status().ok().flatten().is_none());
        if !running {
            if std::env::var("SPECTRA_SERVICES").as_deref() != Ok("spawn") && unit_installed() {
                let _ = std::process::Command::new("systemctl")
                    .args(["--user", "start", UNIT])
                    .status();
            } else {
                let mut cmd = Command::new(command);
                if categories {
                    cmd.env("PROTON_BRIDGE_CATEGORIES", "1");
                }
                let child = cmd
                    .args(["--grpc", "--no-window"])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .kill_on_drop(true)
                    .spawn()
                    .map_err(|e| {
                        format!("can't start Proton Mail Bridge ({command}): {}", e.kind())
                    })?;
                *self.child.lock().unwrap() = Some(child);
                eprintln!("mail: started Proton Mail Bridge");
            }
        }
        for _ in 0..60 {
            spectra_rt::time::sleep(Duration::from_millis(500)).await;
            if answers(port).await {
                return Ok(());
            }
        }
        Err("Proton Mail Bridge didn't start".into())
    }

    /// Stops the Bridge we started (not one we found, not the unit).
    pub fn stop(&self) {
        if let Some(mut c) = self.child.lock().unwrap().take() {
            let _ = c.kill();
        }
    }
}
