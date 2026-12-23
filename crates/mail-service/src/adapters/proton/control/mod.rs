//! Proton's sign-in in Mail (M12): Mail drives Proton Mail Bridge over the
//! gRPC control Bridge's own window uses (`--grpc`): Login, then the code
//! or the mailbox password Bridge asks for (as events on its stream), and
//! on success the user's Bridge password, which the account keeps. The
//! Proton password goes to Bridge and is dropped.

mod cert;
mod config;
mod grpc;
mod wire;

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use base64::Engine;
use spectra_mail_core::Config;
use spectra_mail_core::config::Bridge;
use spectra_rt::BoxFuture;

use crate::ports::signin::{Answer, Login, Result, SignIn, SignInError, Step};
use grpc::{Channel, Reply, Status};
use wire::{Event, Login as Ev};

#[cfg(test)]
pub use cert::PREFIX as CERT_FOLDER_PREFIX;
pub use config::FILE as CONFIG_FILE;

/// How long Bridge may take to answer a step (Proton's servers behind it).
const STEP: Duration = Duration::from_secs(90);

struct Session {
    channel: Channel,
    events: Reply,
}

#[derive(Default)]
pub struct BridgeControl {
    /// Sign-ins waiting for an answer, by the address typed.
    open: Mutex<HashMap<String, Session>>,
}

/// A failed call: the connection gone (`no_bridge`), its control held
/// by Bridge's own window (`busy`), else Bridge's answer (`server`).
fn failed(method: &'static str) -> impl Fn(Status) -> SignInError {
    move |s| match s.code {
        grpc::ALREADY_EXISTS => SignInError::Busy,
        0 => SignInError::Unreachable(format!("{method}: {}", s.message)),
        c => SignInError::Other(format!("{method}: status {c}")),
    }
}

fn b64(s: &str) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD
        .encode(s.as_bytes())
        .into_bytes()
}

/// Bridge's control, waiting for a Bridge that is starting (its file is
/// written at each start; an old one points at a socket that's gone).
async fn channel(cfg: &Config) -> Result<Channel> {
    let mut last = String::from("Bridge's control file isn't there");
    // A Bridge we start may take a while; one that runs answers at once.
    let tries = if cfg.proton.bridge == Bridge::Run {
        40
    } else {
        3
    };
    for _ in 0..tries {
        if let Some(c) = config::read(&cfg.proton.settings) {
            match grpc::connect(&c).await {
                Ok(ch) => return Ok(ch),
                Err(e) => last = e.message,
            }
        }
        spectra_rt::time::sleep(Duration::from_millis(500)).await;
    }
    Err(SignInError::Unreachable(last))
}

impl BridgeControl {
    async fn begin(&self, cfg: &Config, address: &str, password: String) -> Result<Step> {
        if cfg.proton.bridge == Bridge::Run {
            super::bridge::RUNNER
                .ensure(
                    &cfg.proton.command,
                    cfg.proton.imap_port,
                    cfg.proton.categories.enable,
                )
                .await
                .map_err(SignInError::Unreachable)?;
        }
        if let Some(old) = self.open.lock().unwrap().remove(address) {
            drop(old);
        }
        let channel = channel(cfg).await?;
        let _: wire::Empty = channel
            .unary("GuiReady", &wire::Empty {})
            .await
            .map_err(failed("GuiReady"))?;
        // Bridge signed in to this account already (its window, or an
        // earlier try that stopped after Bridge): its login, no new one.
        if let Some(login) = signed_in(&channel, address).await? {
            drop(password);
            return Ok(Step::Done(login));
        }
        let events = channel
            .stream(
                "RunEventStream",
                &wire::EventStreamRequest {
                    client_platform: "linux".into(),
                },
            )
            .await
            .map_err(failed("RunEventStream"))?;
        let s = Session { channel, events };
        let req = wire::LoginRequest {
            username: address.into(),
            password: b64(&password),
            use_hv_details: None,
        };
        drop(password);
        let _: wire::Empty = s
            .channel
            .unary("Login", &req)
            .await
            .map_err(failed("Login"))?;
        self.next(address, s).await
    }

    /// Reads Bridge's events up to the next login step.
    async fn next(&self, address: &str, mut s: Session) -> Result<Step> {
        let ev = loop {
            let got = spectra_rt::time::timeout(STEP, s.events.next::<wire::StreamEvent>()).await;
            match got {
                Err(_) => return Err(SignInError::Other("Bridge didn't answer in time".into())),
                Ok(Err(e)) => return Err(failed("RunEventStream")(e)),
                Ok(Ok(None)) => return Err(SignInError::Unreachable("Bridge stopped".into())),
                Ok(Ok(Some(e))) => match e.event {
                    Some(Event::Login(l)) => match l.event {
                        Some(ev) => break ev,
                        None => continue,
                    },
                    Some(Event::Keychain(k)) if k.has_no_keychain.is_some() => {
                        self.end(s).await;
                        return Err(SignInError::NoKeychain);
                    }
                    _ => continue,
                },
            }
        };
        let keep = |step: Step, s: Session| {
            self.open.lock().unwrap().insert(address.to_string(), s);
            Ok(step)
        };
        match ev {
            Ev::TfaRequested(_) | Ev::TfaOrFidoRequested(_) => keep(Step::Code, s),
            Ev::TwoPasswordRequested(_) => keep(Step::SecondPassword, s),
            Ev::HvRequested(h) => {
                self.end(s).await;
                Ok(Step::Captcha(h.hv_url))
            }
            Ev::FidoRequested(_) => {
                self.end(s).await;
                Err(SignInError::SecurityKeyOnly)
            }
            Ev::Error(e) => {
                let err = match e.r#type {
                    0 => SignInError::Refused,
                    1 => SignInError::FreePlan,
                    2 => SignInError::Unreachable(e.message),
                    3 => return keep(Step::Code, s).and(Err(SignInError::WrongCode)),
                    5 => {
                        return keep(Step::SecondPassword, s)
                            .and(Err(SignInError::WrongSecondPassword));
                    }
                    8..=10 => SignInError::SecurityKeyOnly,
                    _ => SignInError::Other(e.message),
                };
                self.end(s).await;
                Err(err)
            }
            Ev::Finished(f) | Ev::AlreadyLoggedIn(f) => {
                let user: std::result::Result<wire::User, _> = s
                    .channel
                    .unary("GetUser", &wire::StringValue { value: f.user_id })
                    .await;
                let user = user.map_err(failed("GetUser"));
                let login = match user {
                    Ok(u) => login_of(&s.channel, address, u).await,
                    Err(e) => Err(e),
                };
                self.end(s).await;
                login.map(Step::Done)
            }
        }
    }

    async fn end(&self, s: Session) {
        let _: std::result::Result<wire::Empty, _> =
            s.channel.unary("StopEventStream", &wire::Empty {}).await;
    }

    async fn reply(&self, address: &str, answer: Answer) -> Result<Step> {
        let s = self
            .open
            .lock()
            .unwrap()
            .remove(address)
            .ok_or(SignInError::NotStarted)?;
        let (method, secret) = match answer {
            Answer::Code(c) => ("Login2FA", c.trim().replace(' ', "")),
            Answer::SecondPassword(p) => ("Login2Passwords", p),
        };
        let req = wire::LoginRequest {
            username: address.into(),
            password: b64(&secret),
            use_hv_details: None,
        };
        drop(secret);
        let _: wire::Empty = s
            .channel
            .unary(method, &req)
            .await
            .map_err(failed(method))?;
        self.next(address, s).await
    }
}

/// The user Bridge has signed in already with `address`, if any.
async fn signed_in(ch: &Channel, address: &str) -> Result<Option<Login>> {
    let list: wire::UserList = ch
        .unary("GetUserList", &wire::Empty {})
        .await
        .map_err(failed("GetUserList"))?;
    let wanted = address.to_lowercase();
    let found = list.users.into_iter().find(|u| {
        u.state == wire::CONNECTED
            && (u.username.to_lowercase() == wanted
                || u.addresses.iter().any(|a| a.to_lowercase() == wanted))
    });
    match found {
        Some(u) => {
            eprintln!("mail: Bridge has this account signed in already");
            login_of(ch, address, u).await.map(Some)
        }
        None => Ok(None),
    }
}

/// The login Bridge gives `user`, with Bridge's certificate.
async fn login_of(ch: &Channel, address: &str, user: wire::User) -> Result<Login> {
    let password = String::from_utf8(user.password)
        .ok()
        .filter(|p| !p.is_empty())
        .ok_or_else(|| SignInError::Other("Bridge gave no password".into()))?;
    let wanted = address.to_lowercase();
    let username = user
        .addresses
        .iter()
        .find(|a| a.to_lowercase() == wanted)
        .or(user.addresses.first())
        .cloned()
        .unwrap_or(user.username);
    Ok(Login {
        username,
        password,
        addresses: user.addresses,
        cert: cert::export(ch).await,
    })
}

impl SignIn for BridgeControl {
    fn start<'a>(
        &'a self,
        cfg: &'a Config,
        address: &'a str,
        password: String,
    ) -> BoxFuture<'a, Result<Step>> {
        Box::pin(self.begin(cfg, address, password))
    }

    fn answer<'a>(&'a self, address: &'a str, answer: Answer) -> BoxFuture<'a, Result<Step>> {
        Box::pin(self.reply(address, answer))
    }

    fn abort<'a>(&'a self, address: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let s = self.open.lock().unwrap().remove(address);
            if let Some(s) = s {
                let _: std::result::Result<wire::Empty, _> = s
                    .channel
                    .unary(
                        "LoginAbort",
                        &wire::LoginAbortRequest {
                            username: address.into(),
                        },
                    )
                    .await;
                self.end(s).await;
            }
        })
    }
}
