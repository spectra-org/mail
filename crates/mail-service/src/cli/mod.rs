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
            let (to, group) = compose_args(args)?;
            command(
                &mut link,
                ClientMsg::Show {
                    seq: 1,
                    view: String::new(),
                    compose: true,
                    to,
                    group,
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
        "Proton password (goes to Bridge, never kept): "
    } else {
        "Password: "
    };
    let password = spectra_servicekit::prompt::prompt(q, true)?;
    let proton = found.kind == "proton";
    let account = AccountConfig {
        name: args.get(1).cloned().unwrap_or_default(),
        kind: found.kind.clone(),
        address,
        username: (!found.username.is_empty()).then_some(found.username),
        imap: found.imap,
        smtp: found.smtp,
        ..Default::default()
    };
    if proton {
        return sign_in(link, account, password).await;
    }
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

/// Proton's sign-in through Bridge (M12): the code or the mailbox password
/// when Bridge asks; a wrong one is asked again.
async fn sign_in(link: &mut Link, account: AccountConfig, password: String) -> anyhow::Result<()> {
    let mut name = account.name.clone();
    if name.is_empty() {
        name = account
            .address
            .split('@')
            .next()
            .unwrap_or_default()
            .to_string();
    }
    let mut seq = 2;
    let mut msg = ClientMsg::SignIn {
        seq,
        account: Some(AccountConfig {
            name: name.clone(),
            ..account
        }),
        name: String::new(),
        password,
    };
    let mut step = String::new();
    loop {
        link.send(&msg).await?;
        let s = seq;
        let r = link
            .within(Duration::from_secs(120), |r: ServerMsg| match r {
                ServerMsg::SignInStep { seq, step, url, .. } if seq == s => Some(Ok((step, url))),
                ServerMsg::Done { seq, error } if seq == s => Some(Err(error)),
                _ => None,
            })
            .await
            .context("no answer from the service")?;
        match r {
            Ok((s, url)) if s == "captcha" => {
                bail!(
                    "Proton wants a human check: sign in once at {url} in a browser, then try again"
                )
            }
            Ok((s, _)) => step = s,
            Err(e) if e.is_empty() => break,
            Err(e) if e == "code" || e == "second_password" => println!("wrong, try again"),
            Err(e) => bail!("{e}"),
        }
        let (code, second) = if step == "code" {
            (
                spectra_servicekit::prompt::prompt("Two-factor code: ", false)?,
                String::new(),
            )
        } else {
            (
                String::new(),
                spectra_servicekit::prompt::prompt("Mailbox password: ", true)?,
            )
        };
        seq += 1;
        msg = ClientMsg::SignInAnswer {
            seq,
            name: name.clone(),
            code,
            second_password: second,
        };
    }
    println!("added");
    Ok(())
}

/// `compose [--to <address>]… [--group <id>]` (Contacts' Write).
fn compose_args(args: &[String]) -> anyhow::Result<(Vec<String>, String)> {
    let (mut to, mut group) = (Vec::new(), String::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match (a.as_str(), it.next()) {
            ("--to", Some(v)) => to.push(v.clone()),
            ("--group", Some(v)) => group = v.clone(),
            _ => bail!("compose [--to <address>]… [--group <id>]"),
        }
    }
    Ok((to, group))
}

#[cfg(test)]
mod compose_tests {
    use super::compose_args;

    #[test]
    fn compose_takes_addresses_and_a_group() {
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let (to, g) = compose_args(&a(&[
            "--to",
            "Ana <a@x.example>",
            "--to",
            "b@x.example",
            "--group",
            "cat:me/c:Family",
        ]))
        .unwrap();
        assert_eq!(to, vec!["Ana <a@x.example>", "b@x.example"]);
        assert_eq!(g, "cat:me/c:Family");
        assert!(compose_args(&a(&["--to"])).is_err());
    }
}
