//! Sign-ins in steps (M12): a provider that offers one (Proton, through
//! Bridge) gets the account's own password, asks for a code or a second
//! password, and ends with the login its servers take; that login is
//! what the account keeps (the keyring), as an added account or a sign-in
//! again. The account's own password is never kept.

use std::sync::Arc;

use spectra_mail_core::config::AccountConfig;
use spectra_mail_core::protocol::ServerMsg;

use super::{Hub, accounts, signin};
use crate::ports::signin::{Answer, SignIn, SignInError, Step};

/// A sign-in waiting for an answer.
pub struct Pending {
    account: AccountConfig,
    again: bool,
}

fn steps_of(c: &AccountConfig) -> Result<&'static dyn SignIn, String> {
    crate::adapters::provider(&c.kind)
        .and_then(|p| p.sign_in())
        .ok_or_else(|| "unsupported".to_string())
}

/// Starts: a new account (`account`) or `name` again.
pub async fn start(
    hub: &Arc<Hub>,
    seq: u64,
    account: Option<AccountConfig>,
    name: &str,
    password: String,
) -> Vec<ServerMsg> {
    let (account, again) = match account {
        Some(mut a) => {
            a.name = a.name.trim().to_string();
            if a.name.is_empty() {
                a.name = a.address.split('@').next().unwrap_or_default().to_string();
            }
            (a, false)
        }
        None => match hub.live(name) {
            Some(l) => (l.account.config.clone(), true),
            None => return done(seq, Err("not_found".into())),
        },
    };
    if password.is_empty() {
        return done(seq, Err("no_password".into()));
    }
    let flow = match steps_of(&account) {
        Ok(f) => f,
        Err(e) => return done(seq, Err(e)),
    };
    let cfg = hub.config();
    let step = flow.start(&cfg, &account.address, password).await;
    settle(hub, seq, Pending { account, again }, step).await
}

pub async fn answer(
    hub: &Arc<Hub>,
    seq: u64,
    name: &str,
    code: String,
    second: String,
) -> Vec<ServerMsg> {
    let Some(p) = hub.signing.lock().unwrap().remove(name) else {
        return done(seq, Err("not_started".into()));
    };
    let flow = match steps_of(&p.account) {
        Ok(f) => f,
        Err(e) => return done(seq, Err(e)),
    };
    let a = if second.is_empty() {
        Answer::Code(code)
    } else {
        Answer::SecondPassword(second)
    };
    let step = flow.answer(&p.account.address, a).await;
    settle(hub, seq, p, step).await
}

pub async fn abort(hub: &Arc<Hub>, name: &str) {
    let p = hub.signing.lock().unwrap().remove(name);
    if let Some(p) = p
        && let Ok(f) = steps_of(&p.account)
    {
        f.abort(&p.account.address).await;
    }
}

fn done(seq: u64, r: Result<(), String>) -> Vec<ServerMsg> {
    vec![ServerMsg::Done {
        seq,
        error: r.err().unwrap_or_default(),
    }]
}

async fn settle(
    hub: &Arc<Hub>,
    seq: u64,
    p: Pending,
    step: Result<Step, SignInError>,
) -> Vec<ServerMsg> {
    let name = p.account.name.clone();
    let ask = |step: &str, url: String| ServerMsg::SignInStep {
        seq,
        name: name.clone(),
        step: step.into(),
        url,
    };
    match step {
        Ok(Step::Code) => {
            hub.signing.lock().unwrap().insert(name.clone(), p);
            vec![ask("code", String::new())]
        }
        Ok(Step::SecondPassword) => {
            hub.signing.lock().unwrap().insert(name.clone(), p);
            vec![ask("second_password", String::new())]
        }
        Ok(Step::Captcha(url)) => vec![ask("captcha", url)],
        Err(e @ (SignInError::WrongCode | SignInError::WrongSecondPassword)) => {
            // Still waiting: the same step again, with the error.
            hub.signing.lock().unwrap().insert(name.clone(), p);
            done(seq, Err(e.kind().into()))
        }
        Err(e) => {
            // The reason has a method, a status or an I/O error, no secret.
            if let SignInError::Unreachable(why) | SignInError::Other(why) = &e {
                eprintln!("mail: sign-in stopped: {} ({why})", e.kind());
            }
            done(seq, Err(e.kind().into()))
        }
        Ok(Step::Done(login)) => {
            eprintln!(
                "mail: signed in through the provider ({} addresses)",
                login.addresses.len()
            );
            let r = if p.again {
                if let Some(cert) = login.cert {
                    accounts::keep_cert(hub, &name, cert);
                }
                signin::login(hub, &name, login.password).await
            } else {
                let mut c = p.account;
                if c.tls_cert.is_none() {
                    c.tls_cert = login.cert;
                }
                if login.username.to_lowercase() != c.address.to_lowercase() {
                    c.username = Some(login.username.clone());
                }
                for a in login.addresses {
                    if a.to_lowercase() != c.address.to_lowercase() && !c.aliases.contains(&a) {
                        c.aliases.push(a);
                    }
                }
                accounts::add(hub, c, login.password).await
            };
            done(seq, r)
        }
    }
}
