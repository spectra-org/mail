//! SMTP lines: replies (multi-line), commands, DATA's dot-stuffing.

use spectra_rt::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

use crate::adapters::net::Stream;
use crate::ports::{RemoteError, Result};

fn io(e: std::io::Error) -> RemoteError {
    RemoteError::Network(e.kind().to_string())
}

pub async fn write(c: &mut BufReader<Stream>, line: &str) -> Result<()> {
    write_bytes(c, line.as_bytes()).await
}

pub async fn write_bytes(c: &mut BufReader<Stream>, b: &[u8]) -> Result<()> {
    let s = c.get_mut();
    s.write_all(b).await.map_err(io)?;
    s.flush().await.map_err(io)
}

/// Reads a reply; Err unless its code is `code` (the reply's text then).
pub async fn expect(c: &mut BufReader<Stream>, code: u16) -> Result<String> {
    let mut all = String::new();
    loop {
        let mut line = String::new();
        if c.read_line(&mut line).await.map_err(io)? == 0 {
            return Err(RemoteError::Network("connection closed".into()));
        }
        all.push_str(&line);
        if line.len() < 4 || line.as_bytes()[3] != b'-' {
            let got: u16 = line.get(..3).and_then(|c| c.parse().ok()).unwrap_or(0);
            if got == code {
                return Ok(all);
            }
            return Err(RemoteError::Protocol(line.trim_end().to_string()));
        }
    }
}

/// CRLF line ends, a leading dot doubled, a final CRLF.
pub fn stuffed(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len() + 64);
    let mut start = true;
    let mut prev = 0u8;
    for &b in raw {
        if start && b == b'.' {
            out.push(b'.');
        }
        if b == b'\n' && prev != b'\r' {
            out.push(b'\r');
        }
        out.push(b);
        start = b == b'\n';
        prev = b;
    }
    if !out.ends_with(b"\r\n") {
        out.extend_from_slice(b"\r\n");
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn dots_and_line_ends() {
        assert_eq!(super::stuffed(b"a\n.b\r\n..c"), b"a\r\n..b\r\n...c\r\n");
    }
}
