//! `spectra-mail config check <file>`: loads a mail.toml as the service would
//! (types, ranges), without a service or a socket; runs when home-manager builds
//! the file.

use anyhow::{Context, bail};
use spectra_mail_core::config::file::parse_mail_toml;

pub fn run(args: &[String]) -> anyhow::Result<()> {
    let [sub, path] = args else {
        bail!("usage: config check <file>");
    };
    if sub != "check" {
        bail!("config: unknown command {sub:?} (check)");
    }
    let text = std::fs::read_to_string(path).with_context(|| format!("read {path}"))?;
    parse_mail_toml(&text)?;
    println!("{path}: ok");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(text: &str) -> String {
        let p = std::env::temp_dir().join(format!(
            "mail-check-{}-{}.toml",
            std::process::id(),
            text.len()
        ));
        std::fs::write(&p, text).unwrap();
        p.to_string_lossy().into_owned()
    }

    fn check(text: &str) -> anyhow::Result<()> {
        run(&["check".into(), file(text)])
    }

    #[test]
    fn accepts_a_typed_setting() {
        check("[compose]\nspellcheck = [\"en_US\", \"de_DE\"]\n").unwrap();
    }

    #[test]
    fn rejects_an_unknown_key() {
        assert!(check("nonsense = 1\n").is_err());
    }
}
