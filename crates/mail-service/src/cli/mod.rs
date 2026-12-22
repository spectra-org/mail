//! The CLI: a client of the service like the window (role `cli`). It
//! starts the service when none runs.

pub mod app;
mod print;

use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, bail};
use spectra_mail_core::config::AccountConfig;
use spectra_mail_core::launch;
use spectra_mail_core::paths::{self, env};
use spectra_mail_core::protocol::{ClientMsg, Role, ServerMsg, State};
use spectra_servicekit::link::{Link, connect_or_start};

/// How long a command waits for the service (a sign-in check takes a while).
const WAIT: Duration = Duration::from_secs(60);

pub fn socket() -> anyhow::Result<PathBuf> {
    paths::socket(&env).context("no XDG_RUNTIME_DIR (or SPECTRA_SOCKET)")
}

pub async fn connect() -> anyhow::Result<(Link, State)> {
    let sock = socket()?;
    let mut link = connect_or_start(&sock, || {
        let bin = launch::service_binary(&env, launch::own_dir().as_deref());
        let log = paths::state_dir(&env)
            .context("no state dir")?
            .join("service.log");
        launch::start_service(&env, &bin, &["serve"], &log)?;
        Ok(())
    })
    .await?;
    link.send(&ClientMsg::Hello {
        client: "spectra-mail".into(),
        role: Role::Cli,
    })
    .await?;
    let state = link
        .until(|m: ServerMsg| match m {
            ServerMsg::State { state } => Some(state),
            _ => None,
        })
        .await?;
    Ok((link, state))
}

/// Sends `m` (its seq 1) and waits for its answer.
async fn ask<T>(
    link: &mut Link,
    m: ClientMsg,
    pick: impl FnMut(ServerMsg) -> Option<anyhow::Result<T>>,
) -> anyhow::Result<T> {
    link.send(&m).await?;
    link.within(WAIT, pick)
        .await
        .context("no answer from the service")?
}

async fn command(link: &mut Link, m: ClientMsg) -> anyhow::Result<()> {
    ask(link, m, |r| match r {
        ServerMsg::Done { seq: 1, error } if error.is_empty() => Some(Ok(())),
        ServerMsg::Done { seq: 1, error } => Some(Err(anyhow::anyhow!(error))),
        _ => None,
    })
    .await
}

pub async fn run(cmd: &str, args: &[String]) -> anyhow::Result<()> {
    let (mut link, state) = connect().await?;
    match cmd {
        "status" => {
            if args.first().is_some_and(|a| a == "--json") {
                println!("{}", serde_json::to_string(&state)?);
            } else {
                print!("{}", print::status_text(&state));
            }
            Ok(())
        }
        "quit" => link.send(&ClientMsg::Quit).await,
        "sync" => {
            command(
                &mut link,
                ClientMsg::Sync {
                    seq: 1,
                    account: args.first().cloned().unwrap_or_default(),
                },
            )
            .await
        }
        "list" => {
            let view = args
                .first()
                .cloned()
                .unwrap_or_else(|| "unified:inbox".into());
            let query = args.get(1..).unwrap_or_default().join(" ");
            let rows = ask(
                &mut link,
                ClientMsg::List {
                    seq: 1,
                    view,
                    query,
                    offset: 0,
                    limit: 50,
                },
                |r| match r {
                    ServerMsg::List { seq: 1, rows, .. } => Some(Ok(rows)),
                    ServerMsg::Done { seq: 1, error } => Some(Err(anyhow::anyhow!(error))),
                    _ => None,
                },
            )
            .await?;
            print!("{}", print::rows_text(&rows));
            Ok(())
        }
        "search" => {
            Box::pin(run(
                "list",
                &[["unified:inbox".to_string()].as_slice(), args].concat(),
            ))
            .await
        }
        "add" => add(&mut link, args).await,
        "remove" => {
            let Some(name) = args.first() else {
                bail!("remove <account>")
            };
            command(
                &mut link,
                ClientMsg::RemoveAccount {
                    seq: 1,
                    name: name.clone(),
                },
            )
            .await
        }
        "compose" => {
            command(
                &mut link,
                ClientMsg::Show {
                    seq: 1,
                    view: String::new(),
                    compose: true,
                },
            )
            .await?;
            app::run(spectra_qsapp::Args::parse(vec!["open".into()])?)
        }
        _ => bail!("unknown command {cmd:?} (spectra-mail help)"),
    }
}

/// `add <address> [name]`: what autodetect finds, a password, a check.
async fn add(link: &mut Link, args: &[String]) -> anyhow::Result<()> {
    let Some(address) = args.first().cloned() else {
        bail!("add <address> [name]")
    };
    let found = ask(
        link,
        ClientMsg::Discover {
            seq: 1,
            address: address.clone(),
        },
        |r| match r {
            ServerMsg::Found { seq: 1, found } => Some(Ok(found)),
            ServerMsg::Done { seq: 1, error } => Some(Err(anyhow::anyhow!(error))),
            _ => None,
        },
    )
    .await?;
    println!(
        "{} ({}){}",
        if found.provider.is_empty() {
            &found.kind
        } else {
            &found.provider
        },
        found.source,
        if found.note.is_empty() {
            String::new()
        } else {
            format!(": {}", found.note)
        }
    );
    if found.needs.iter().any(|n| n == "servers") {
        bail!("its servers are not known: add it in the window, or declare it in mail.toml");
    }
    let q = if found.kind == "proton" {
        "Bridge password: "
    } else {
        "Password: "
    };
    let password = spectra_servicekit::prompt::prompt(q, true)?;
    let account = AccountConfig {
        name: args.get(1).cloned().unwrap_or_default(),
        kind: found.kind.clone(),
        address,
        username: (!found.username.is_empty()).then_some(found.username),
        imap: found.imap,
        smtp: found.smtp,
        ..Default::default()
    };
    link.send(&ClientMsg::AddAccount {
        seq: 2,
        account,
        password,
    })
    .await?;
    let err = link
        .within(WAIT, |r: ServerMsg| match r {
            ServerMsg::Done { seq: 2, error } => Some(error),
            _ => None,
        })
        .await
        .context("no answer from the service")?;
    if !err.is_empty() {
        bail!("{err}");
    }
    println!("added");
    Ok(())
}
