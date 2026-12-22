//! Where Bridge's control answers: `grpcServerConfig.json` in Bridge's
//! settings folder, written by Bridge at each start (a unix socket or a
//! port on 127.0.0.1, its certificate, a token).

use serde::Deserialize;

pub const FILE: &str = "grpcServerConfig.json";

#[derive(Deserialize, Clone, Default)]
pub struct ServerConfig {
    #[serde(default)]
    pub port: u16,
    #[serde(default)]
    pub cert: String,
    #[serde(default)]
    pub token: String,
    #[serde(default, rename = "fileSocketPath")]
    pub socket: String,
}

/// Bridge's settings folder: `[proton] settings`, else
/// `$XDG_CONFIG_HOME/protonmail/bridge-v3`.
pub fn folder(settings: &str) -> Option<std::path::PathBuf> {
    if !settings.is_empty() {
        return Some(settings.into());
    }
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|d| !d.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config"))
        })?;
    Some(base.join("protonmail/bridge-v3"))
}

pub fn read(settings: &str) -> Option<ServerConfig> {
    let p = folder(settings)?.join(FILE);
    serde_json::from_slice(&std::fs::read(p).ok()?).ok()
}
