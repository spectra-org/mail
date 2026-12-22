//! One connection: `hello`, then the state on every change, the events its
//! role may see, and the answers to its requests. Requests that wait on
//! the server (a body, a sign-in) run on their own task.

use std::sync::Arc;
use std::time::Duration;

use spectra_mail_core::protocol::{ClientMsg, Role, ServerMsg};
use spectra_rt::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, NextLine};
use spectra_rt::net::{UnixListener, UnixStream};
use spectra_rt::sync::broadcast::error::RecvError;
use spectra_rt::sync::mpsc;
use spectra_servicekit::wire::line;

use super::{Event, Hub, commands};

pub async fn accept(listener: UnixListener, hub: Arc<Hub>) {
    let mut conns = spectra_rt::JoinSet::new();
    loop {
        spectra_rt::select! {
            a = listener.accept() => match a {
                Ok((s, _)) => conns.spawn(client(s, hub.clone())),
                Err(_) => spectra_rt::time::sleep(Duration::from_millis(100)).await,
            },
            Some(_) = conns.join_next() => {}
        }
    }
}

fn state_for(hub: &Hub, role: Role) -> ServerMsg {
    let s = hub.state.borrow().clone();
    ServerMsg::State {
        state: if role.sees_mail() { s } else { s.for_host() },
    }
}

async fn client(s: UnixStream, hub: Arc<Hub>) {
    let mut w = s.clone();
    let mut lines = BufReader::new(s).lines();
    let mut state = hub.state.subscribe();
    let mut events = hub.events.subscribe();
    let mut role = Role::default();
    let (later_tx, mut later) = mpsc::unbounded_channel::<Vec<ServerMsg>>();
    if send(&mut w, &hub.hello).await.is_err() {
        return;
    }
    // The state comes after `hello`: a host never sees the full one.
    state.borrow_and_update();
    let mut said = false;
    loop {
        let out: Vec<ServerMsg> = spectra_rt::select! {
            l = lines.next_line() => match l {
                Ok(Some(l)) => match serde_json::from_str::<ClientMsg>(&l) {
                    Ok(ClientMsg::Hello { role: r, .. }) => {
                        role = r;
                        said = true;
                        let mut out = vec![state_for(&hub, role)];
                        if r == Role::App && let Some((view, compose)) = hub.window.lock().unwrap().take() {
                            out.push(ServerMsg::Show { view, compose });
                        }
                        out
                    }
                    Ok(ClientMsg::Quit) => {
                        hub.stop.notify_one();
                        Vec::new()
                    }
                    Ok(m) => {
                        let (hub, tx) = (hub.clone(), later_tx.clone());
                        drop(spectra_rt::spawn(async move {
                            let _ = tx.send(commands::run(&hub, role, m).await);
                        }));
                        Vec::new()
                    }
                    Err(e) => {
                        eprintln!("mail: a client's line: {e}");
                        Vec::new()
                    }
                },
                _ => return,
            },
            Some(m) = later.recv() => m,
            c = state.changed() => match c {
                Ok(()) => {
                    state.borrow_and_update();
                    if said { vec![state_for(&hub, role)] } else { Vec::new() }
                }
                Err(_) => return,
            },
            e = events.recv() => match e {
                Ok(Event::Changed(accounts)) if role.sees_mail() => vec![ServerMsg::Changed { accounts }],
                Ok(Event::Show { view, compose }) if role == Role::App => {
                    hub.window.lock().unwrap().take();
                    vec![ServerMsg::Show { view, compose }]
                }
                Ok(Event::Bye) => {
                    let _ = send(&mut w, &ServerMsg::Bye).await;
                    return;
                }
                Ok(_) | Err(RecvError::Lagged(_)) => Vec::new(),
                Err(RecvError::Closed) => return,
            },
        };
        for m in out {
            if send(&mut w, &m).await.is_err() {
                return;
            }
        }
    }
}

async fn send(w: &mut UnixStream, m: &ServerMsg) -> std::io::Result<()> {
    w.write_all(line(m).as_bytes()).await
}
