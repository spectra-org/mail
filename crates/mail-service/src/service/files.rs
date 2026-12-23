//! Attachments on demand: taken from the cached message (fetched first
//! when only its header is here), written into the cache dir to open, or
//! saved where the window's file dialog said. Names never reach a log.

use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use super::Hub;
use super::mail::{raw, stored};
use crate::domain::message::parse::attachments;

/// A file name from a sender: its last part, no hidden or empty names.
pub fn safe_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let clean: String = base
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .trim_start_matches('.')
        .to_string();
    if clean.is_empty() {
        "attachment".into()
    } else {
        clean
    }
}

fn write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    f.write_all(bytes)
}

/// The cached copy of one attachment: whole or not there, so the opener never
/// gets a file a cut-short write left behind. Written beside it, then renamed.
fn cache(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if std::fs::metadata(path).is_ok_and(|m| m.len() == bytes.len() as u64) {
        return Ok(());
    }
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);
    write(&part, bytes)?;
    std::fs::rename(&part, path)
}

/// `dir/name`, or `dir/name (2)`… when taken.
fn free(dir: &Path, name: &str) -> PathBuf {
    let p = dir.join(name);
    if !p.exists() {
        return p;
    }
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s, format!(".{e}")),
        _ => (name, String::new()),
    };
    (2..)
        .map(|n| dir.join(format!("{stem} ({n}){ext}")))
        .find(|p| !p.exists())
        .expect("a free name")
}

/// One attachment (`index`) or all (`None`): into the cache to open, or
/// saved to `save` (a file for one; a folder for one or all).
pub async fn attachment(
    hub: &Hub,
    wire: &str,
    index: Option<usize>,
    save: Option<&str>,
) -> Result<PathBuf, String> {
    let s = stored(hub, wire).ok_or("no such message")?;
    let r = raw(hub, &s).await.ok_or("offline: not fetched yet")?;
    let all = attachments(&r);
    let picked: Vec<_> = match index {
        Some(i) => vec![all.get(i).ok_or("no such attachment")?.clone()],
        None => all,
    };
    let io = |e: std::io::Error| e.kind().to_string();
    match save.map(PathBuf::from) {
        Some(to) if to.is_dir() => {
            for (a, bytes) in &picked {
                write(&free(&to, &safe_name(&a.name)), bytes).map_err(io)?;
            }
            Ok(to)
        }
        Some(to) => {
            let (_, bytes) = picked.first().ok_or("no attachment")?;
            write(&to, bytes).map_err(io)?;
            Ok(to)
        }
        None => {
            let base = hub.cache_dir.as_ref().ok_or("no cache dir")?;
            let dir = base
                .join("attachments")
                .join(format!("{}-{}", s.envelope.account, s.id));
            std::fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(&dir)
                .map_err(io)?;
            let mut last = dir.clone();
            for (a, bytes) in &picked {
                last = dir.join(safe_name(&a.name));
                cache(&last, bytes).map_err(io)?;
            }
            Ok(if index.is_some() { last } else { dir })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_from_senders_stay_inside() {
        assert_eq!(safe_name("../../etc/passwd"), "passwd");
        assert_eq!(safe_name("..\\x.exe"), "x.exe");
        assert_eq!(safe_name(".bashrc"), "bashrc");
        assert_eq!(safe_name("  "), "attachment");
        assert_eq!(safe_name("plan v2.pdf"), "plan v2.pdf");
    }
}
