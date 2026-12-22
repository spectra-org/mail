//! Push over IMAP IDLE on a session of its own.

use std::time::Duration;

use async_imap::extensions::idle::IdleResponse;
use spectra_mail_core::config::AccountConfig;
use spectra_rt::BoxFuture;

use super::connect::{self, ImapSession, error};
use crate::ports::push::Push;
use crate::ports::{RemoteError, Result};

pub struct Idle {
    s: Option<ImapSession>,
    selected: String,
}

impl Idle {
    /// None when the server has no IDLE (the domain polls).
    pub async fn open(account: &AccountConfig, secret: &str) -> Result<Option<Box<dyn Push>>> {
        let server = account
            .imap
            .clone()
            .ok_or_else(|| RemoteError::Protocol("no IMAP server set".into()))?;
        let mut s =
            connect::login(&server, account.user(), secret, account.tls_cert.as_deref()).await?;
        if !s.capabilities().await.map_err(error)?.has_str("IDLE") {
            let _ = s.logout().await;
            return Ok(None);
        }
        Ok(Some(Box::new(Idle {
            s: Some(s),
            selected: String::new(),
        })))
    }

    async fn wait_now(&mut self, mailbox: &str, timeout: Duration) -> Result<bool> {
        let mut s = self
            .s
            .take()
            .ok_or_else(|| RemoteError::Network("connection lost".into()))?;
        if self.selected != mailbox {
            s.select(mailbox).await.map_err(error)?;
            self.selected = mailbox.into();
        }
        let mut h = s.idle();
        h.init().await.map_err(error)?;
        let r = {
            let (fut, _stop) = h.wait_with_timeout(timeout);
            fut.await.map_err(error)?
        };
        self.s = Some(h.done().await.map_err(error)?);
        Ok(matches!(r, IdleResponse::NewData(_)))
    }
}

impl Push for Idle {
    fn wait<'a>(&'a mut self, mailbox: &'a str, timeout: Duration) -> BoxFuture<'a, Result<bool>> {
        Box::pin(self.wait_now(mailbox, timeout))
    }
}
