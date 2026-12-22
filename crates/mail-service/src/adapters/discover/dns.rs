//! A small DNS client for SRV records (RFC 6186): one UDP question to the
//! first resolver in /etc/resolv.conf.

use std::net::UdpSocket;
use std::time::Duration;

fn resolver() -> Option<String> {
    let conf = std::fs::read_to_string("/etc/resolv.conf").ok()?;
    let ns = conf
        .lines()
        .find_map(|l| l.trim().strip_prefix("nameserver"))?
        .trim();
    Some(if ns.contains(':') {
        format!("[{ns}]:53")
    } else {
        format!("{ns}:53")
    })
}

pub fn query(name: &str, id: u16) -> Vec<u8> {
    let mut q = id.to_be_bytes().to_vec();
    q.extend([0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0]);
    for label in name.trim_end_matches('.').split('.') {
        q.push(label.len() as u8);
        q.extend(label.as_bytes());
    }
    q.extend([0, 0, 33, 0, 1]);
    q
}

/// A (possibly compressed) name at `i`; returns it and the index after it.
fn read_name(p: &[u8], mut i: usize) -> Option<(String, usize)> {
    let mut labels = Vec::new();
    let mut end = None;
    for _ in 0..64 {
        let len = *p.get(i)? as usize;
        if len == 0 {
            return Some((labels.join("."), end.unwrap_or(i + 1)));
        }
        if len & 0xC0 == 0xC0 {
            let ptr = ((len & 0x3F) << 8) | *p.get(i + 1)? as usize;
            end.get_or_insert(i + 2);
            i = ptr;
            continue;
        }
        labels.push(String::from_utf8_lossy(p.get(i + 1..i + 1 + len)?).into_owned());
        i += 1 + len;
    }
    None
}

/// SRV answers: (target, port), by priority then weight (higher first).
pub fn parse(p: &[u8], id: u16) -> Vec<(String, u16)> {
    let go = || -> Option<Vec<(u16, u16, String, u16)>> {
        if p.len() < 12 || u16::from_be_bytes([p[0], p[1]]) != id {
            return None;
        }
        let qd = u16::from_be_bytes([p[4], p[5]]);
        let an = u16::from_be_bytes([p[6], p[7]]);
        let mut i = 12;
        for _ in 0..qd {
            i = read_name(p, i)?.1 + 4;
        }
        let mut out = Vec::new();
        for _ in 0..an {
            i = read_name(p, i)?.1;
            let t = u16::from_be_bytes([*p.get(i)?, *p.get(i + 1)?]);
            let len = u16::from_be_bytes([*p.get(i + 8)?, *p.get(i + 9)?]) as usize;
            let d = i + 10;
            if t == 33 {
                let prio = u16::from_be_bytes([*p.get(d)?, *p.get(d + 1)?]);
                let weight = u16::from_be_bytes([*p.get(d + 2)?, *p.get(d + 3)?]);
                let port = u16::from_be_bytes([*p.get(d + 4)?, *p.get(d + 5)?]);
                let target = read_name(p, d + 6)?.0;
                if !target.is_empty() && target != "." {
                    out.push((prio, u16::MAX - weight, target, port));
                }
            }
            i = d + len;
        }
        Some(out)
    };
    let mut v = go().unwrap_or_default();
    v.sort();
    v.into_iter().map(|(_, _, t, p)| (t, p)).collect()
}

/// Blocking: asks the resolver (3 s at most).
pub fn srv(name: &str) -> Vec<(String, u16)> {
    let Some(ns) = resolver() else {
        return Vec::new();
    };
    let id = (std::process::id() as u16) ^ (name.len() as u16).rotate_left(7);
    let Ok(sock) = UdpSocket::bind(if ns.starts_with('[') {
        "[::]:0"
    } else {
        "0.0.0.0:0"
    }) else {
        return Vec::new();
    };
    let _ = sock.set_read_timeout(Some(Duration::from_secs(3)));
    if sock.send_to(&query(name, id), &ns).is_err() {
        return Vec::new();
    }
    let mut buf = [0u8; 1500];
    match sock.recv(&mut buf) {
        Ok(n) => parse(&buf[..n], id),
        Err(_) => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_srv_answer() {
        let mut p = query("_imaps._tcp.example.org", 7);
        p[2] = 0x81;
        p[7] = 1; // one answer
        p.extend([0xC0, 12, 0, 33, 0, 1, 0, 0, 0, 60, 0, 0]);
        let mut rdata = vec![0, 0, 0, 1, 0x03, 0xE1];
        for l in ["imap", "example", "org"] {
            rdata.push(l.len() as u8);
            rdata.extend(l.as_bytes());
        }
        rdata.push(0);
        let n = p.len();
        p[n - 1] = rdata.len() as u8;
        p.extend(rdata);
        assert_eq!(parse(&p, 7), [("imap.example.org".to_string(), 993)]);
        assert!(parse(&p, 8).is_empty(), "another question's answer");
    }
}
