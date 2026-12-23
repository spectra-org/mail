//! The fake IMAP server: one task per connection.

pub mod cmd;
mod fetch;
pub mod gluon;
mod manage;

use spectra_rt::io::{
    AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader,
};
use spectra_rt::tcp::{TcpListener, TcpStream};

use std::sync::atomic::Ordering::SeqCst;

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
        Security::Plain => run(fake, tcp, true).await,
        Security::Tls => {
            let s = fake
                .cert
                .as_ref()
                .expect("cert")
                .acceptor()
                .accept(tcp)
                .await?;
            run(fake, s, true).await
        }
        Security::Starttls => {
            let Some(tcp) = before_tls(&fake, tcp).await? else {
                return Ok(());
            };
            let s = fake
                .cert
                .as_ref()
                .expect("cert")
                .acceptor()
                .accept(tcp)
                .await?;
            run(fake, s, false).await
        }
    }
}

/// Before STARTTLS: only CAPABILITY, NOOP, LOGOUT and STARTTLS.
async fn before_tls(fake: &Fake, mut tcp: TcpStream) -> std::io::Result<Option<TcpStream>> {
    tcp.write_all(b"* OK [CAPABILITY IMAP4rev1 STARTTLS LOGINDISABLED] fake ready\r\n")
        .await?;
    let mut r = BufReader::new(tcp.clone());
    loop {
        let mut line = String::new();
        if r.read_line(&mut line).await? == 0 {
            return Ok(None);
        }
        fake.log.lock().unwrap().push(line.trim_end().to_string());
        let t = cmd::tokens(line.trim_end());
        let (tag, verb) = (
            t.first().cloned().unwrap_or_default(),
            t.get(1).map(|v| v.to_ascii_uppercase()),
        );
        let reply = match verb.as_deref() {
            Some("CAPABILITY") => {
                format!("* CAPABILITY IMAP4rev1 STARTTLS LOGINDISABLED\r\n{tag} OK done\r\n")
            }
            Some("NOOP") => format!("{tag} OK done\r\n"),
            Some("STARTTLS") => {
                tcp.write_all(format!("{tag} OK begin TLS\r\n").as_bytes())
                    .await?;
                return Ok(Some(tcp));
            }
            Some("LOGOUT") => {
                tcp.write_all(format!("* BYE\r\n{tag} OK done\r\n").as_bytes())
                    .await?;
                return Ok(None);
            }
            _ => format!("{tag} BAD STARTTLS first\r\n"),
        };
        tcp.write_all(reply.as_bytes()).await?;
    }
}

/// A command line with its literals (APPEND's message).
async fn read_command<R: AsyncRead + Unpin, W: AsyncWrite + Unpin>(
    r: &mut BufReader<R>,
    w: &mut W,
) -> std::io::Result<Option<(String, Vec<Vec<u8>>)>> {
    let mut line = String::new();
    let mut lits = Vec::new();
    loop {
        let mut part = String::new();
        if r.read_line(&mut part).await? == 0 {
            return Ok(None);
        }
        let part = part.trim_end_matches(['\r', '\n']);
        let lit = part
            .strip_suffix('}')
            .and_then(|p| p.rsplit_once('{'))
            .and_then(|(head, n)| {
                Some((
                    head,
                    n.trim_end_matches('+').parse::<usize>().ok()?,
                    n.ends_with('+'),
                ))
            });
        match lit {
            Some((head, n, plus)) => {
                line.push_str(head);
                line.push_str("{}");
                if !plus {
                    w.write_all(b"+ Ready\r\n").await?;
                    w.flush().await?;
                }
                let mut buf = vec![0; n];
                r.read_exact(&mut buf).await?;
                lits.push(buf);
            }
            None => {
                line.push_str(part);
                return Ok(Some((line, lits)));
            }
        }
    }
}

struct Session {
    fake: Fake,
    selected: Option<String>,
    authed: bool,
}

async fn run<S: AsyncRead + AsyncWrite + Unpin + Send + 'static>(
    fake: Fake,
    s: S,
    greet: bool,
) -> std::io::Result<()> {
    let (rd, mut w) = spectra_rt::io::split(s);
    let mut r = BufReader::new(rd);
    if greet {
        w.write_all(b"* OK fake IMAP ready\r\n").await?;
        w.flush().await?;
    }
    let mut ses = Session {
        fake,
        selected: None,
        authed: false,
    };
    while let Some((line, lits)) = read_command(&mut r, &mut w).await? {
        let t = cmd::tokens(&line);
        let logged = if t.get(1).is_some_and(|v| v.eq_ignore_ascii_case("LOGIN")) {
            format!("{} LOGIN ***", t[0])
        } else {
            line.clone()
        };
        ses.fake.log.lock().unwrap().push(logged);
        let tag = t.first().cloned().unwrap_or_default();
        let verb = t.get(1).map(|v| v.to_ascii_uppercase()).unwrap_or_default();
        if verb == "IDLE" {
            idle(&mut ses, &tag, &mut r, &mut w).await?;
            continue;
        }
        let out = ses.command(&tag, &verb, &t[2.min(t.len())..], &lits);
        w.write_all(&out).await?;
        w.flush().await?;
        if verb == "LOGOUT" {
            return Ok(());
        }
    }
    Ok(())
}

/// IDLE: "+ idling", then `* n EXISTS` on each change until DONE.
async fn idle<R: AsyncRead + Unpin, W: AsyncWrite + Unpin>(
    ses: &mut Session,
    tag: &str,
    r: &mut BufReader<R>,
    w: &mut W,
) -> std::io::Result<()> {
    w.write_all(b"+ idling\r\n").await?;
    w.flush().await?;
    let changed = ses.fake.changed.clone();
    loop {
        let mut line = String::new();
        let got = spectra_rt::future::or(async { Some(r.read_line(&mut line).await) }, async {
            changed.notified().await;
            None
        })
        .await;
        match got {
            Some(Ok(0)) | Some(Err(_)) => return Ok(()),
            Some(Ok(_)) => {
                w.write_all(format!("{tag} OK IDLE done\r\n").as_bytes())
                    .await?;
                w.flush().await?;
                return Ok(());
            }
            None => {
                w.write_all(&ses.exists()).await?;
                w.flush().await?;
            }
        }
    }
}

impl Session {
    fn exists(&self) -> Vec<u8> {
        let st = self.fake.store.lock().unwrap();
        match self.selected.as_ref().and_then(|b| st.boxes.get(b)) {
            Some(b) => format!("* {} EXISTS\r\n", b.msgs.len()).into_bytes(),
            None => Vec::new(),
        }
    }

    fn command(&mut self, tag: &str, verb: &str, args: &[String], lits: &[Vec<u8>]) -> Vec<u8> {
        let ok = |s: &str| format!("{tag} OK {s}\r\n").into_bytes();
        let no = |s: &str| format!("{tag} NO {s}\r\n").into_bytes();
        let caps = format!(
            "* CAPABILITY IMAP4rev1 IDLE MOVE UIDPLUS SPECIAL-USE{}\r\n",
            if self.fake.condstore {
                " CONDSTORE"
            } else {
                ""
            }
        );
        match verb {
            "CAPABILITY" => [caps.into_bytes(), ok("done")].concat(),
            "NOOP" | "CHECK" => [self.exists(), ok("done")].concat(),
            "ID" => [b"* ID NIL\r\n".to_vec(), ok("done")].concat(),
            "LOGOUT" => [b"* BYE\r\n".to_vec(), ok("done")].concat(),
            "LOGIN" => {
                let (u, p) = (
                    args.first().map(String::as_str),
                    args.get(1).map(String::as_str),
                );
                let refused = self
                    .fake
                    .refuse_logins
                    .try_update(SeqCst, SeqCst, |n| n.checked_sub(1))
                    .is_ok();
                if refused {
                    no("no such user")
                } else if u == Some(&self.fake.user) && p == Some(&self.fake.password) {
                    self.authed = true;
                    ok("[CAPABILITY IMAP4rev1 IDLE MOVE] logged in")
                } else {
                    no("[AUTHENTICATIONFAILED] wrong user or password")
                }
            }
            _ if !self.authed => format!("{tag} BAD log in first\r\n").into_bytes(),
            "LIST" | "LSUB" => {
                let st = self.fake.store.lock().unwrap();
                let mut out = Vec::new();
                for (name, b) in &st.boxes {
                    let attrs = b.attrs.join(" ");
                    out.extend(
                        format!(
                            "* {verb} (\\HasNoChildren{}{attrs}) \"/\" \"{name}\"\r\n",
                            if attrs.is_empty() { "" } else { " " }
                        )
                        .into_bytes(),
                    );
                }
                [out, ok("done")].concat()
            }
            "SELECT" | "EXAMINE" => self.select(tag, args),
            "CLOSE" | "UNSELECT" => {
                self.selected = None;
                ok("done")
            }
            "EXPUNGE" => self.expunge(tag),
            "APPEND" => {
                let name = args.first().cloned().unwrap_or_default();
                let flags = args
                    .get(1)
                    .filter(|f| f.starts_with('('))
                    .map(|f| cmd::list(f))
                    .unwrap_or_default();
                let fl: Vec<&str> = flags.iter().map(String::as_str).collect();
                if !self.fake.store.lock().unwrap().boxes.contains_key(&name) {
                    return no("[TRYCREATE] no such mailbox");
                }
                let raw = lits.first().cloned().unwrap_or_default();
                if let Some(why) = self.refused(&raw) {
                    if self.fake.gluon && name != gluon::RECOVERED {
                        self.fake.deliver(gluon::RECOVERED, &raw, &fl);
                    }
                    return no(&why);
                }
                self.fake.deliver(&name, &raw, &fl);
                ok("append done")
            }
            "UID" => self.uid(tag, args),
            "CREATE" | "RENAME" | "DELETE" => self.manage(tag, verb, args),
            _ => format!("{tag} BAD unknown command\r\n").into_bytes(),
        }
    }

    /// Why an APPEND is refused: the tests' switch, or Gluon's address check.
    fn refused(&self, raw: &[u8]) -> Option<String> {
        use std::sync::atomic::Ordering;
        if self.fake.refuse_appends.load(Ordering::Relaxed) {
            return Some("append refused".into());
        }
        let bad = self.fake.gluon.then(|| gluon::bad_address(raw)).flatten()?;
        Some(format!("failed to parse addresses: {bad:?}: expected @"))
    }

    fn select(&mut self, tag: &str, args: &[String]) -> Vec<u8> {
        let name = args.first().cloned().unwrap_or_default();
        let st = self.fake.store.lock().unwrap();
        let Some(b) = st.boxes.get(&name) else {
            return format!("{tag} NO no such mailbox\r\n").into_bytes();
        };
        let mut out = format!(
            "* FLAGS (\\Answered \\Flagged \\Deleted \\Seen \\Draft)\r\n* {} EXISTS\r\n* 0 RECENT\r\n* OK [UIDVALIDITY {}] ok\r\n* OK [UIDNEXT {}] ok\r\n",
            b.msgs.len(),
            b.uidvalidity,
            b.uidnext
        );
        if self.fake.condstore {
            out.push_str(&format!("* OK [HIGHESTMODSEQ {}] ok\r\n", st.modseq.max(1)));
        }
        out.push_str(&format!("{tag} OK [READ-WRITE] selected\r\n"));
        drop(st);
        self.selected = Some(name);
        out.into_bytes()
    }

    fn expunge(&mut self, tag: &str) -> Vec<u8> {
        let Some(b) = self.selected.clone() else {
            return format!("{tag} BAD select first\r\n").into_bytes();
        };
        let seqs: Vec<usize> = {
            let st = self.fake.store.lock().unwrap();
            st.boxes[&b]
                .msgs
                .iter()
                .enumerate()
                .filter(|(_, m)| m.flags.iter().any(|f| f.eq_ignore_ascii_case("\\Deleted")))
                .map(|(i, _)| i + 1)
                .collect()
        };
        self.fake.store.lock().unwrap().expunge(&b);
        let mut out: Vec<u8> = seqs
            .iter()
            .rev()
            .flat_map(|s| format!("* {s} EXPUNGE\r\n").into_bytes())
            .collect();
        out.extend(format!("{tag} OK expunged\r\n").into_bytes());
        out
    }
}
