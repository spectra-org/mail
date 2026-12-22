//! The fake SMTP submission server: what it accepts lands in its store's
//! `sent`, in the INBOX when sent to the account's own address, and in
//! Sent when it plays Bridge (`saves_sent`).

use base64::Engine;
use spectra_rt::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use spectra_rt::tcp::{TcpListener, TcpStream};

use crate::{Fake, Security};

pub async fn serve(fake: Fake, listener: TcpListener) {
    while let Ok((s, _)) = listener.accept().await {
        let f = fake.clone();
        spectra_rt::spawn(async move {
            let _ = handle(f, s).await;
        });
    }
}

async fn handle(fake: Fake, tcp: TcpStream) -> std::io::Result<()> {
    match fake.security {
        Security::Plain => session(&fake, tcp, true, true).await.map(|_| ()),
        Security::Tls => {
            let s = fake
                .cert
                .as_ref()
                .expect("cert")
                .acceptor()
                .accept(tcp)
                .await?;
            session(&fake, s, true, true).await.map(|_| ())
        }
        Security::Starttls => {
            if !session(&fake, tcp.clone(), true, false).await? {
                return Ok(());
            }
            let s = fake
                .cert
                .as_ref()
                .expect("cert")
                .acceptor()
                .accept(tcp)
                .await?;
            session(&fake, s, false, true).await.map(|_| ())
        }
    }
}

fn b64(s: &str) -> String {
    base64::engine::general_purpose::STANDARD
        .decode(s.trim())
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .unwrap_or_default()
}

/// One phase of a session; true when it ended in STARTTLS.
async fn session<S: AsyncRead + AsyncWrite + Unpin + Send + 'static>(
    fake: &Fake,
    s: S,
    greet: bool,
    secure: bool,
) -> std::io::Result<bool> {
    let (rd, mut w) = spectra_rt::io::split(s);
    let mut r = BufReader::new(rd);
    if greet {
        w.write_all(b"220 fake ESMTP ready\r\n").await?;
        w.flush().await?;
    }
    let (mut authed, mut from, mut rcpt) = (false, String::new(), Vec::<String>::new());
    loop {
        let mut line = String::new();
        if r.read_line(&mut line).await? == 0 {
            return Ok(false);
        }
        let l = line.trim_end();
        let up = l.to_ascii_uppercase();
        let reply: String = if up.starts_with("EHLO") || up.starts_with("HELO") {
            if secure {
                "250-fake\r\n250-AUTH PLAIN LOGIN\r\n250 8BITMIME\r\n".into()
            } else {
                "250-fake\r\n250 STARTTLS\r\n".into()
            }
        } else if up == "STARTTLS" && !secure {
            w.write_all(b"220 go ahead\r\n").await?;
            w.flush().await?;
            return Ok(true);
        } else if !secure {
            "530 STARTTLS first\r\n".into()
        } else if up.starts_with("AUTH PLAIN") {
            let mut arg = l[10..].trim().to_string();
            if arg.is_empty() {
                w.write_all(b"334 \r\n").await?;
                w.flush().await?;
                let mut a = String::new();
                r.read_line(&mut a).await?;
                arg = a.trim().to_string();
            }
            let parts: Vec<String> = b64(&arg).split('\0').map(String::from).collect();
            authed = parts.get(1) == Some(&fake.user) && parts.get(2) == Some(&fake.password);
            if authed {
                "235 ok\r\n".into()
            } else {
                "535 bad credentials\r\n".into()
            }
        } else if up.starts_with("AUTH LOGIN") {
            let mut got = Vec::new();
            for prompt in ["334 VXNlcm5hbWU6\r\n", "334 UGFzc3dvcmQ6\r\n"] {
                w.write_all(prompt.as_bytes()).await?;
                w.flush().await?;
                let mut a = String::new();
                r.read_line(&mut a).await?;
                got.push(b64(&a));
            }
            authed = got[0] == fake.user && got[1] == fake.password;
            if authed {
                "235 ok\r\n".into()
            } else {
                "535 bad credentials\r\n".into()
            }
        } else if up.starts_with("MAIL FROM:") {
            if !authed {
                "530 auth first\r\n".into()
            } else {
                from = l[10..].trim().trim_matches(['<', '>']).to_string();
                rcpt.clear();
                "250 ok\r\n".into()
            }
        } else if up.starts_with("RCPT TO:") {
            rcpt.push(l[8..].trim().trim_matches(['<', '>']).to_string());
            "250 ok\r\n".into()
        } else if up == "DATA" {
            w.write_all(b"354 go\r\n").await?;
            w.flush().await?;
            let mut data = Vec::new();
            loop {
                let mut d = String::new();
                if r.read_line(&mut d).await? == 0 {
                    return Ok(false);
                }
                if d == ".\r\n" || d == ".\n" {
                    break;
                }
                let d = d.strip_prefix('.').unwrap_or(&d);
                data.extend(d.as_bytes());
            }
            deliver(fake, &from, &rcpt, &data);
            "250 queued\r\n".into()
        } else if up == "QUIT" {
            w.write_all(b"221 bye\r\n").await?;
            w.flush().await?;
            return Ok(false);
        } else if up == "RSET" || up == "NOOP" {
            "250 ok\r\n".into()
        } else {
            "502 not here\r\n".into()
        };
        w.write_all(reply.as_bytes()).await?;
        w.flush().await?;
    }
}

fn deliver(fake: &Fake, from: &str, rcpt: &[String], data: &[u8]) {
    let mut st = fake.store.lock().unwrap();
    st.sent.push((from.into(), rcpt.to_vec(), data.to_vec()));
    if let Some(p) = &fake.sent_log {
        let head = data
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .map_or(data, |i| &data[..i]);
        let line = format!(
            "rcpt={}\n{}\n\n",
            rcpt.join(","),
            String::from_utf8_lossy(head)
        );
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(p)
            .and_then(|mut f| std::io::Write::write_all(&mut f, line.as_bytes()));
    }
    let to_self = rcpt.iter().any(|r| r.eq_ignore_ascii_case(&fake.user));
    if fake.saves_sent && st.boxes.contains_key("Sent") {
        st.append("Sent", data, &["\\Seen"]);
    }
    if to_self {
        st.append("INBOX", data, &[]);
    }
    drop(st);
    fake.changed.notify_waiters();
}
