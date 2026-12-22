//! Sender over SMTP submission: TLS from the first byte or STARTTLS, AUTH
//! PLAIN, the same TLS and pinning as IMAP (a small client of our own:
//! lettre can't pin one certificate, which Bridge needs).

mod wire;

use base64::Engine;
use spectra_mail_core::config::{AccountConfig, Security, Server};
use spectra_rt::BoxFuture;
use spectra_rt::io::BufReader;

use crate::adapters::net::{self, Stream};
use crate::ports::send::Sender;
use crate::ports::{RemoteError, Result};
use wire::{expect, stuffed, write};

pub struct Smtp {
    server: Option<Server>,
    user: String,
    secret: String,
    pin: Option<String>,
}

impl Smtp {
    pub fn new(a: &AccountConfig, secret: &str) -> Smtp {
        Smtp {
            server: a.smtp.clone(),
            user: a.user().to_string(),
            secret: secret.to_string(),
            pin: a.tls_cert.clone(),
        }
    }

    async fn open(&self, server: &Server) -> Result<BufReader<Stream>> {
        let tcp = net::tcp(&server.host, server.port).await?;
        let pin = self.pin.as_deref();
        let mut c = match server.security {
            Security::Tls => BufReader::new(net::tls(tcp, &server.host, pin).await?),
            Security::None if !spectra_mail_core::config::account::is_loopback(&server.host) => {
                return Err(RemoteError::Tls("no TLS is only for 127.0.0.1".into()));
            }
            _ => BufReader::new(Stream::Plain(tcp)),
        };
        expect(&mut c, 220).await?;
        write(&mut c, "EHLO spectra-mail\r\n").await?;
        let ehlo = expect(&mut c, 250).await?;
        if server.security != Security::Starttls {
            return Ok(c);
        }
        if !ehlo.to_ascii_uppercase().contains("STARTTLS") {
            return Err(RemoteError::Tls("the server offers no STARTTLS".into()));
        }
        write(&mut c, "STARTTLS\r\n").await?;
        expect(&mut c, 220).await?;
        let Stream::Plain(tcp) = c.into_inner() else {
            unreachable!()
        };
        let mut c = BufReader::new(net::tls(tcp, &server.host, pin).await?);
        write(&mut c, "EHLO spectra-mail\r\n").await?;
        expect(&mut c, 250).await?;
        Ok(c)
    }

    async fn send_now(&self, from: &str, rcpt: &[String], raw: &[u8]) -> Result<()> {
        let server = self
            .server
            .clone()
            .ok_or_else(|| RemoteError::Protocol("no SMTP server set".into()))?;
        let mut c = self.open(&server).await?;
        let auth = base64::engine::general_purpose::STANDARD
            .encode(format!("\0{}\0{}", self.user, self.secret));
        write(&mut c, &format!("AUTH PLAIN {auth}\r\n")).await?;
        match expect(&mut c, 235).await {
            Err(RemoteError::Protocol(e)) if e.starts_with("535") || e.starts_with("530") => {
                return Err(RemoteError::Auth);
            }
            r => r?,
        };
        write(&mut c, &format!("MAIL FROM:<{from}>\r\n")).await?;
        expect(&mut c, 250).await?;
        for r in rcpt {
            write(&mut c, &format!("RCPT TO:<{r}>\r\n")).await?;
            expect(&mut c, 250).await?;
        }
        write(&mut c, "DATA\r\n").await?;
        expect(&mut c, 354).await?;
        let mut data = stuffed(raw);
        data.extend_from_slice(b".\r\n");
        wire::write_bytes(&mut c, &data).await?;
        expect(&mut c, 250).await?;
        write(&mut c, "QUIT\r\n").await?;
        let _ = expect(&mut c, 221).await;
        Ok(())
    }
}

impl Sender for Smtp {
    fn send<'a>(
        &'a self,
        from: &'a str,
        rcpt: &'a [String],
        raw: &'a [u8],
    ) -> BoxFuture<'a, Result<()>> {
        Box::pin(self.send_now(from, rcpt, raw))
    }
}
