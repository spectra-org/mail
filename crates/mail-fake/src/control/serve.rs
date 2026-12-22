//! The fake control's HTTP/2: TLS on the unix socket, one task per call;
//! unary calls answer at once, `RunEventStream` stays open (one at a
//! time, as Bridge) and gets the login's events.

use base64::Engine;
use bytes::{Bytes, BytesMut};
use h2::server::SendResponse;
use prost::Message;
use tokio_util::compat::FuturesAsyncReadCompatExt;

use super::wire::{self, Event, Login};
use super::{Control, ProtonUser};

pub async fn accept(c: Control, l: spectra_rt::net::UnixListener) {
    let acceptor = c.cert.acceptor_h2();
    while let Ok((s, _)) = l.accept().await {
        let (c, acceptor) = (c.clone(), acceptor.clone());
        drop(spectra_rt::spawn(async move {
            let Ok(tls) = acceptor.accept(s).await else {
                return;
            };
            let Ok(mut conn) = h2::server::handshake(tls.compat()).await else {
                return;
            };
            while let Some(Ok((req, respond))) = conn.accept().await {
                drop(spectra_rt::spawn(call(c.clone(), req, respond)));
            }
        }));
    }
}

fn frame(m: &impl Message) -> Bytes {
    let body = m.encode_to_vec();
    let mut b = BytesMut::with_capacity(5 + body.len());
    b.extend_from_slice(&[0]);
    b.extend_from_slice(&(body.len() as u32).to_be_bytes());
    b.extend_from_slice(&body);
    b.freeze()
}

fn status(mut r: SendResponse<Bytes>, code: u32, message: &str) {
    let resp = http::Response::builder()
        .header("content-type", "application/grpc")
        .header("grpc-status", code.to_string())
        .header("grpc-message", message)
        .body(())
        .unwrap();
    let _ = r.send_response(resp, true);
}

fn reply(mut r: SendResponse<Bytes>, m: &impl Message) {
    let resp = http::Response::builder()
        .header("content-type", "application/grpc")
        .body(())
        .unwrap();
    if let Ok(mut s) = r.send_response(resp, false) {
        let _ = s.send_data(frame(m), false);
        let mut t = http::HeaderMap::new();
        t.insert("grpc-status", http::HeaderValue::from_static("0"));
        let _ = s.send_trailers(t);
    }
}

fn unb64(b: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD
        .decode(b)
        .map(|v| String::from_utf8_lossy(&v).into_owned())
        .unwrap_or_default()
}

async fn call(c: Control, req: http::Request<h2::RecvStream>, respond: SendResponse<Bytes>) {
    let method = req
        .uri()
        .path()
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .to_string();
    let token = req
        .headers()
        .get("server-token")
        .and_then(|v| v.to_str().ok())
        .map(String::from);
    let mut body = req.into_body();
    let mut buf = BytesMut::new();
    while let Some(Ok(d)) = body.data().await {
        let _ = body.flow_control().release_capacity(d.len());
        buf.extend_from_slice(&d);
    }
    c.log.lock().unwrap().push(method.clone());
    if token.as_deref() != Some(c.token.as_str()) {
        return status(respond, 16, "invalid server token");
    }
    let msg = if buf.len() >= 5 {
        buf.split_off(5).freeze()
    } else {
        Bytes::new()
    };
    match method.as_str() {
        "RunEventStream" => stream(c, respond).await,
        "StopEventStream" => {
            c.stream.lock().unwrap().take();
            reply(respond, &wire::Empty {});
        }
        "GuiReady" => reply(respond, &wire::Empty {}),
        "Login" => {
            let r = wire::LoginRequest::decode(msg).unwrap_or_default();
            login(&c, &r.username, &unb64(&r.password));
            reply(respond, &wire::Empty {});
        }
        "Login2FA" => {
            let r = wire::LoginRequest::decode(msg).unwrap_or_default();
            code(&c, &unb64(&r.password));
            reply(respond, &wire::Empty {});
        }
        "Login2Passwords" => {
            let r = wire::LoginRequest::decode(msg).unwrap_or_default();
            second(&c, &unb64(&r.password));
            reply(respond, &wire::Empty {});
        }
        "LoginAbort" => {
            *c.login.lock().unwrap() = Default::default();
            reply(respond, &wire::Empty {});
        }
        "GetUserList" => {
            let signed = c.signed.lock().unwrap().clone();
            let users = signed
                .iter()
                .map(|&i| user(&format!("u{i}"), &c.users[i]))
                .collect();
            reply(respond, &wire::UserList { users });
        }
        "ExportTLSCertificates" => {
            let dir = wire::StringValue::decode(msg).unwrap_or_default().value;
            reply(respond, &wire::Empty {});
            // As Bridge: after the answer, the certificate and its key.
            if let Some(pem) = c.imap_cert.clone() {
                spectra_rt::time::sleep(std::time::Duration::from_millis(50)).await;
                let d = std::path::Path::new(&dir);
                let _ = std::fs::write(d.join("cert.pem"), pem);
                let _ = std::fs::write(d.join("key.pem"), "fake key");
            }
        }
        "GetUser" => {
            let id = wire::StringValue::decode(msg).unwrap_or_default().value;
            match id
                .strip_prefix('u')
                .and_then(|i| i.parse::<usize>().ok())
                .and_then(|i| c.users.get(i))
            {
                Some(u) => reply(respond, &user(&id, u)),
                None => status(respond, 5, "user not found"),
            }
        }
        _ => status(respond, 12, "not in the fake"),
    }
}

fn user(id: &str, u: &ProtonUser) -> wire::User {
    wire::User {
        id: id.into(),
        username: u.address.split('@').next().unwrap_or_default().into(),
        avatar_text: String::new(),
        state: 2,
        split_mode: false,
        used_bytes: 0,
        total_bytes: 0,
        password: u.bridge_password.clone().into_bytes(),
        addresses: u.addresses.clone(),
    }
}

async fn stream(c: Control, mut respond: SendResponse<Bytes>) {
    let (tx, mut rx) = spectra_rt::sync::mpsc::unbounded_channel();
    {
        let mut s = c.stream.lock().unwrap();
        if s.as_ref().is_some_and(|t| !t.is_closed()) {
            drop(s);
            return status(respond, 6, "the service is already streaming");
        }
        *s = Some(tx);
    }
    let resp = http::Response::builder()
        .header("content-type", "application/grpc")
        .body(())
        .unwrap();
    let Ok(mut out) = respond.send_response(resp, false) else {
        return;
    };
    // Something the client doesn't read first, as Bridge sends many.
    let _ = out.send_data(
        frame(&wire::StreamEvent {
            event: Some(Event::App(wire::Empty {})),
        }),
        false,
    );
    while let Some(b) = rx.recv().await {
        if out.send_data(b, false).is_err() {
            break;
        }
    }
    let mut t = http::HeaderMap::new();
    t.insert("grpc-status", http::HeaderValue::from_static("0"));
    let _ = out.send_trailers(t);
}

fn send(c: &Control, e: Event) {
    if let Some(t) = c.stream.lock().unwrap().as_ref() {
        let _ = t.send(frame(&wire::StreamEvent { event: Some(e) }));
    }
}

fn event(c: &Control, l: Login) {
    send(c, Event::Login(wire::LoginEvent { event: Some(l) }));
}

fn error(c: &Control, kind: i32) {
    event(
        c,
        Login::Error(wire::LoginError {
            r#type: kind,
            message: String::new(),
        }),
    );
}

fn ask(c: &Control, address: &str, u: usize) {
    let user = &c.users[u];
    let mut l = c.login.lock().unwrap();
    let name = wire::Username {
        username: address.into(),
    };
    if user.code.is_some() && l.stage.is_empty() {
        l.stage = "code";
        drop(l);
        event(c, Login::TfaRequested(name));
    } else if user.mailbox_password.is_some() && l.stage != "second" {
        l.stage = "second";
        drop(l);
        event(c, Login::TwoPasswordRequested(name));
    } else {
        *l = Default::default();
        drop(l);
        c.signed.lock().unwrap().push(u);
        event(
            c,
            Login::Finished(wire::Finished {
                user_id: format!("u{u}"),
                was_signed_out: false,
            }),
        );
    }
}

fn login(c: &Control, address: &str, password: &str) {
    let found = c.users.iter().position(|u| {
        u.address.eq_ignore_ascii_case(address)
            || u.addresses.iter().any(|a| a.eq_ignore_ascii_case(address))
    });
    match found {
        Some(i) if c.users[i].password == password => {
            if c.no_keychain {
                send(
                    c,
                    Event::Keychain(wire::KeychainEvent {
                        has_no_keychain: Some(wire::Empty {}),
                    }),
                );
                return;
            }
            if c.signed.lock().unwrap().contains(&i) {
                event(
                    c,
                    Login::AlreadyLoggedIn(wire::Finished {
                        user_id: format!("u{i}"),
                        was_signed_out: false,
                    }),
                );
                return;
            }
            *c.login.lock().unwrap() = super::Login {
                user: Some(i),
                stage: "",
            };
            ask(c, address, i);
        }
        _ => error(c, 0),
    }
}

fn code(c: &Control, code: &str) {
    let (u, stage) = {
        let l = c.login.lock().unwrap();
        (l.user, l.stage)
    };
    match u {
        Some(i) if stage == "code" => {
            if c.users[i].code.as_deref() == Some(code) {
                c.login.lock().unwrap().stage = "code done";
                ask(c, &c.users[i].address.clone(), i);
            } else {
                error(c, 3);
            }
        }
        _ => error(c, 4),
    }
}

fn second(c: &Control, password: &str) {
    let (u, stage) = {
        let l = c.login.lock().unwrap();
        (l.user, l.stage)
    };
    match u {
        Some(i) if stage == "second" => {
            if c.users[i].mailbox_password.as_deref() == Some(password) {
                *c.login.lock().unwrap() = Default::default();
                c.signed.lock().unwrap().push(i);
                event(
                    c,
                    Login::Finished(wire::Finished {
                        user_id: format!("u{i}"),
                        was_signed_out: false,
                    }),
                );
            } else {
                error(c, 5);
            }
        }
        _ => error(c, 6),
    }
}
