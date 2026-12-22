//! How the CLI prints the state and lists.

use spectra_mail_core::model::{Row, Status};
use spectra_mail_core::protocol::State;

pub fn status_text(s: &State) -> String {
    let mut out = format!("{} unread\n", s.unread);
    if s.accounts.is_empty() {
        out.push_str("no accounts: spectra-mail add <address>, or Add account in the window\n");
    }
    for a in &s.accounts {
        let st = match a.status {
            Status::Connecting => "connecting",
            Status::Online => "online",
            Status::Offline => "offline",
            Status::SignIn => "sign in needed",
            Status::Off => "off",
        };
        out.push_str(&format!(
            "{:<14} {:<7} {:<16} {:>4} unread",
            a.name, a.kind, st, a.unread
        ));
        if a.pending > 0 {
            out.push_str(&format!(", {} waiting to go out", a.pending));
        }
        if !a.error.is_empty() {
            out.push_str(&format!(" ({})", a.error));
        }
        out.push('\n');
    }
    out
}

pub fn rows_text(rows: &[Row]) -> String {
    rows.iter()
        .map(|r| {
            let from = if r.from_name.is_empty() {
                &r.from_addr
            } else {
                &r.from_name
            };
            format!(
                "{} {:<10} {:<24.24} {}{}\n",
                if r.unread { "*" } else { " " },
                r.account,
                from,
                r.subject,
                if r.count > 1 {
                    format!(" ({})", r.count)
                } else {
                    String::new()
                }
            )
        })
        .collect()
}
