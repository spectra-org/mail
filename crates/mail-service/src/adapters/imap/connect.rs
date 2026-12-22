//! Signing in: TCP, TLS (from the first byte or after STARTTLS), LOGIN.

use async_imap::{Client, Session};
use spectra_mail_core::config::{Security, Server};

use crate::adapters::net::{self, Stream};
use crate::ports::RemoteError;

pub type ImapSession = Session<Stream>;

pub fn error(e: async_imap::error::Error) -> RemoteError {
    use async_imap::error::Error as E;
    match e {
        E::Io(e) => RemoteError::Network(e.kind().to_string()),
        E::ConnectionLost => RemoteError::Network("connection lost".into()),
        E::No(s) | E::Bad(s) => RemoteError::Protocol(s),
        e => RemoteError::Protocol(e.to_string()),
    }
}

async fn greeting(c: &mut Client<Stream>) -> Result<(), RemoteError> {
    match c.read_response().await {
        Ok(Some(_)) => Ok(()),
        Ok(None) => Err(RemoteError::Network("no greeting".into())),
        Err(e) => Err(RemoteError::Network(e.kind().to_string())),
    }
}

/// A signed-in session; `pin`: the only certificate trusted.
pub async fn login(
    server: &Server,
    user: &str,
    secret: &str,
    pin: Option<&str>,
) -> Result<ImapSession, RemoteError> {
    let tcp = net::tcp(&server.host, server.port).await?;
    let client = match server.security {
        Security::Tls => {
            let mut c = Client::new(net::tls(tcp, &server.host, pin).await?);
            greeting(&mut c).await?;
            c
        }
        Security::Starttls => {
            let mut c = Client::new(Stream::Plain(tcp));
            greeting(&mut c).await?;
            c.run_command_and_check_ok("STARTTLS", None)
                .await
                .map_err(error)?;
            let Stream::Plain(tcp) = c.into_inner() else {
                unreachable!()
            };
            Client::new(net::tls(tcp, &server.host, pin).await?)
        }
        Security::None => {
            if !spectra_mail_core::config::account::is_loopback(&server.host) {
                return Err(RemoteError::Tls("no TLS is only for 127.0.0.1".into()));
            }
            let mut c = Client::new(Stream::Plain(tcp));
            greeting(&mut c).await?;
            c
        }
    };
    match client.login(user, secret).await {
        Ok(s) => Ok(s),
        Err((async_imap::error::Error::No(_), _)) => Err(RemoteError::Auth),
        Err((e, _)) => Err(error(e)),
    }
}
