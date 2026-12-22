//! A small gRPC client over HTTP/2 for Bridge's control socket: TLS
//! pinned to the certificate Bridge wrote, ALPN h2, the token as
//! `server-token`. Unary calls and one server stream; no compression.

use std::sync::Arc;

use bytes::{Buf, Bytes, BytesMut};
use futures_rustls::rustls::pki_types::{IpAddr, ServerName};
use h2::RecvStream;
use h2::client::SendRequest;
use prost::Message;
use tokio_util::compat::FuturesAsyncReadCompatExt;

use super::config::ServerConfig;
use crate::adapters::net;

/// A gRPC failure: its status code (0 none: the connection) and words.
#[derive(Debug, Clone)]
pub struct Status {
    pub code: u32,
    pub message: String,
}

impl Status {
    fn io(e: impl std::fmt::Display) -> Status {
        Status {
            code: 0,
            message: e.to_string(),
        }
    }
}

pub const ALREADY_EXISTS: u32 = 6;

#[derive(Clone)]
pub struct Channel {
    send: SendRequest<Bytes>,
    token: String,
}

pub async fn connect(cfg: &ServerConfig) -> Result<Channel, Status> {
    let mut tls = (*net::config(Some(&cfg.cert)).map_err(Status::io)?).clone();
    tls.alpn_protocols = vec![b"h2".to_vec()];
    let connector = futures_rustls::TlsConnector::from(Arc::new(tls));
    let name = ServerName::IpAddress(IpAddr::from(std::net::Ipv4Addr::LOCALHOST));
    let (send, conn) = if cfg.socket.is_empty() {
        let tcp = net::tcp("127.0.0.1", cfg.port).await.map_err(Status::io)?;
        let s = connector.connect(name, tcp).await.map_err(Status::io)?;
        let (send, conn) = h2::client::handshake(s.compat())
            .await
            .map_err(Status::io)?;
        (
            send,
            Box::pin(conn) as std::pin::Pin<Box<dyn Future<Output = _> + Send>>,
        )
    } else {
        let unix = spectra_rt::net::UnixStream::connect(&cfg.socket)
            .await
            .map_err(Status::io)?;
        let s = connector.connect(name, unix).await.map_err(Status::io)?;
        let (send, conn) = h2::client::handshake(s.compat())
            .await
            .map_err(Status::io)?;
        (
            send,
            Box::pin(conn) as std::pin::Pin<Box<dyn Future<Output = _> + Send>>,
        )
    };
    drop(spectra_rt::spawn(async move {
        let _ = conn.await;
    }));
    Ok(Channel {
        send,
        token: cfg.token.clone(),
    })
}

fn frame(m: &impl Message) -> Bytes {
    let body = m.encode_to_vec();
    let mut b = BytesMut::with_capacity(5 + body.len());
    b.extend_from_slice(&[0]);
    b.extend_from_slice(&(body.len() as u32).to_be_bytes());
    b.extend_from_slice(&body);
    b.freeze()
}

fn status_of(h: &http::HeaderMap) -> Option<Status> {
    let code: u32 = h.get("grpc-status")?.to_str().ok()?.parse().ok()?;
    let message = h
        .get("grpc-message")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    Some(Status { code, message })
}

impl Channel {
    async fn call(&self, method: &str, m: &impl Message) -> Result<Reply, Status> {
        let req = http::Request::post(format!("http://127.0.0.1/grpc.Bridge/{method}"))
            .header("content-type", "application/grpc")
            .header("te", "trailers")
            .header("server-token", &self.token)
            .body(())
            .map_err(Status::io)?;
        let mut send = self.send.clone().ready().await.map_err(Status::io)?;
        let (resp, mut body) = send.send_request(req, false).map_err(Status::io)?;
        body.send_data(frame(m), true).map_err(Status::io)?;
        let resp = resp.await.map_err(Status::io)?;
        // A trailers-only answer: the status is in the headers.
        if let Some(s) = status_of(resp.headers()).filter(|s| s.code != 0) {
            return Err(s);
        }
        Ok(Reply {
            body: resp.into_body(),
            buf: BytesMut::new(),
        })
    }

    pub async fn unary<R: Message + Default>(
        &self,
        method: &str,
        m: &impl Message,
    ) -> Result<R, Status> {
        let mut r = self.call(method, m).await?;
        let out = r.next().await?.unwrap_or_default();
        r.end().await?;
        Ok(out)
    }

    /// A server stream: `next` until None.
    pub async fn stream(&self, method: &str, m: &impl Message) -> Result<Reply, Status> {
        self.call(method, m).await
    }
}

pub struct Reply {
    body: RecvStream,
    buf: BytesMut,
}

impl Reply {
    /// The next message, None at the end (an error status as Err).
    pub async fn next<R: Message + Default>(&mut self) -> Result<Option<R>, Status> {
        loop {
            if self.buf.len() >= 5 {
                let len = u32::from_be_bytes([self.buf[1], self.buf[2], self.buf[3], self.buf[4]]);
                if self.buf.len() >= 5 + len as usize {
                    self.buf.advance(5);
                    let msg = self.buf.split_to(len as usize);
                    return R::decode(msg.freeze()).map(Some).map_err(Status::io);
                }
            }
            match self.body.data().await {
                Some(Ok(d)) => {
                    let _ = self.body.flow_control().release_capacity(d.len());
                    self.buf.extend_from_slice(&d);
                }
                Some(Err(e)) => return Err(Status::io(e)),
                None => {
                    self.end().await?;
                    return Ok(None);
                }
            }
        }
    }

    async fn end(&mut self) -> Result<(), Status> {
        match self.body.trailers().await {
            Ok(Some(t)) => match status_of(&t) {
                Some(s) if s.code != 0 => Err(s),
                _ => Ok(()),
            },
            Ok(None) => Ok(()),
            Err(e) => Err(Status::io(e)),
        }
    }
}
