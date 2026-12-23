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
    // Counted while connected (M19: Contacts is held only for windows).
    let mut window: Option<Window> = None;
    loop {
        let out: Vec<ServerMsg> = spectra_rt::select! {
            l = lines.next_line() => match l {
                Ok(Some(l)) => match serde_json::from_str::<ClientMsg>(&l) {
                    Ok(ClientMsg::Hello { role: r, .. }) => {
                        if r == Role::App && window.is_none() {
                            window = Some(Window::new(&hub));
                        }
                        role = r;
                        said = true;
                        let mut out = vec![state_for(&hub, role)];
                        if r == Role::App && let Some(show) = hub.window.lock().unwrap().take() {
                            out.push(show);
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
                Ok(Event::Show(show)) if role == Role::App => {
                    hub.window.lock().unwrap().take();
                    vec![*show]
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

/// One open window, counted until its connection ends.
struct Window(Arc<Hub>);

impl Window {
    fn new(hub: &Arc<Hub>) -> Self {
        hub.windows
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Window(hub.clone())
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        self.0
            .windows
            .fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
    }
}
