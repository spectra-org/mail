//! `spectra-mail app open|toggle|close|quit` and `compose`: the Mail window
//! is its own Quickshell process, `qs -p <app dir>/mail-app.qml`, asked over
//! IPC target `mailapp` or started detached (the kit's spectra-qsapp).

use anyhow::Context;
use spectra_mail_core::paths::{self, env};

pub const SPEC: spectra_qsapp::Spec = spectra_qsapp::Spec {
    name: "Mail window",
    entry: "mail-app.qml",
    target: "mailapp",
    shell_id: "spectra-mail",
    shell_dir_env: "SPECTRA_MAIL_SHELL_DIR",
    beside: &["../share/spectra-mail/shell", "../../shell"],
    fallback: "shell",
    service_env: "SPECTRA_MAIL",
};

/// Runs the window's verb; its output goes to `mail/app.log` in the state dir.
pub fn run(args: spectra_qsapp::Args) -> anyhow::Result<()> {
    let log = paths::state_dir(&env)
        .context("HOME is unset; set XDG_STATE_HOME")?
        .join("app.log");
    spectra_qsapp::command(&SPEC, args, &log)
}

/// Opens the window (a notification's click): `<this binary> app open`, detached.
pub fn open_window() {
    let Ok(me) = std::env::current_exe() else {
        return;
    };
    match std::process::Command::new(me)
        .args(["app", "open"])
        .stdin(std::process::Stdio::null())
        .spawn()
    {
        Ok(mut c) => drop(std::thread::spawn(move || c.wait())),
        Err(e) => eprintln!("mail: could not open the window ({})", e.kind()),
    }
}
