//! `spectra-mail-fake`: a fake IMAP and SMTP server with made-up mail, for
//! live checks and the budget probe (on 127.0.0.1 only).
//!   spectra-mail-fake [--imap PORT] [--smtp PORT] [--security plain|tls|starttls]
//!     [--user U] [--password P] [--seed N] [--body-kb K] [--bridge] [--cert-out FILE]
//!     [--sent-log FILE] (what SMTP accepted: recipients and headers)
//!     [--trickle SECS] [--demo NAME]
//!     [--bridge-control DIR [--proton-password P] [--tfa CODE] [--mailbox-password P]]
//! --bridge plays Proton Mail Bridge: its folder tree (with Gluon's
//! Recovered Messages, where a refused APPEND lands), STARTTLS, no
//! CONDSTORE, sent mail kept in Sent. --body-kb gives each seeded plain
//! mail about K KB of quoted history (real sizes). --trickle delivers a new made-up mail
//! every SECS seconds. --demo adds the demo's mail for NAME <user>:
//! conversations over Inbox and Sent, drafts, HTML mail, files, folders.
//! --bridge-control serves a fake of Bridge's gRPC control in DIR (its
//! `grpcServerConfig.json`, M12): USER signs in with the Proton password
//! (default "proton-pass"), the code and mailbox password when given, and
//! gets PASSWORD as the Bridge password.
//! Prints `FAKE imap=<port> smtp=<port>`.

use std::time::{SystemTime, UNIX_EPOCH};

use spectra_mail_fake::{Fake, Security, seed};

fn main() -> anyhow::Result<()> {
    let mut a = std::env::args().skip(1);
    let (mut imap, mut smtp, mut sec) = (0u16, 0u16, Security::Tls);
    let mut sent_log: Option<String> = None;
    let mut trickle = 0u64;
    let mut kb = 0usize;
    let mut demo: Option<String> = None;
    let (mut control, mut proton_pw, mut tfa, mut mailbox) =
        (None::<String>, "proton-pass".to_string(), None, None);
    let (mut user, mut password, mut n, mut bridge, mut cert_out) = (
        "me@fake.example".to_string(),
        "secret".to_string(),
        40usize,
        false,
        None,
    );
    while let Some(k) = a.next() {
        let mut v = || a.next().ok_or_else(|| anyhow::anyhow!("{k} needs a value"));
        match k.as_str() {
            "--imap" => imap = v()?.parse()?,
            "--smtp" => smtp = v()?.parse()?,
            "--security" => {
                sec = match v()?.as_str() {
                    "plain" => Security::Plain,
                    "tls" => Security::Tls,
                    "starttls" => Security::Starttls,
                    s => anyhow::bail!("security {s:?}"),
                }
            }
            "--user" => user = v()?,
            "--password" => password = v()?,
            "--seed" => n = v()?.parse()?,
            "--body-kb" => kb = v()?.parse()?,
            "--bridge" => bridge = true,
            "--demo" => demo = Some(v()?),
            "--cert-out" => cert_out = Some(v()?),
            "--trickle" => trickle = v()?.parse()?,
            "--bridge-control" => control = Some(v()?),
            "--proton-password" => proton_pw = v()?,
            "--tfa" => tfa = Some(v()?),
            "--mailbox-password" => mailbox = Some(v()?),
            "--sent-log" => sent_log = Some(v()?),
            _ => anyhow::bail!("unknown {k}"),
        }
    }
    let mut fake = Fake::new(&user, &password, sec);
    fake.sent_log = sent_log.map(Into::into);
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as i64;
    {
        let mut st = fake.store.lock().unwrap();
        if bridge {
            seed::bridge_layout(&mut st);
        }
        seed::fill_sized(&mut st, &user, now, n, if bridge { "b" } else { "f" }, kb);
        if let Some(name) = demo {
            // A fake that runs until the demo ends: leaking two strings is fine.
            let me = (
                &*Box::leak(name.into_boxed_str()),
                &*Box::leak(user.clone().into_boxed_str()),
            );
            spectra_mail_fake::demo::fill(
                &mut st,
                me,
                now,
                bridge,
                if bridge { "bd" } else { "fd" },
            );
        }
    }
    if bridge {
        fake.condstore = false;
        fake.saves_sent = true;
        fake.gluon = true;
    }
    if let (Some(path), Some(c)) = (cert_out, &fake.cert) {
        std::fs::write(path, &c.pem)?;
    }
    spectra_rt::block_on(async move {
        let il = spectra_rt::tcp::TcpListener::bind(("127.0.0.1", imap)).await?;
        let sl = spectra_rt::tcp::TcpListener::bind(("127.0.0.1", smtp)).await?;
        println!(
            "FAKE imap={} smtp={}",
            il.local_addr()?.port(),
            sl.local_addr()?.port()
        );
        let _i = fake.serve_imap(il);
        let _c = match &control {
            Some(d) => Some(
                spectra_mail_fake::control::Control::new(vec![
                    spectra_mail_fake::control::ProtonUser {
                        address: user.clone(),
                        password: proton_pw.clone(),
                        code: tfa.clone(),
                        mailbox_password: mailbox.clone(),
                        bridge_password: password.clone(),
                        // Bridge 3.27 lists every address of the account.
                        addresses: vec![
                            user.clone(),
                            format!("alias.{user}"),
                            format!("other.{user}"),
                        ],
                    },
                ])
                .with_imap_cert(fake.cert.as_ref().map(|c| c.pem.clone()))
                .serve(std::path::Path::new(d))?,
            ),
            None => None,
        };
        if trickle > 0 {
            let (f, to) = (fake.clone(), user.clone());
            drop(spectra_rt::spawn(async move {
                for i in 0..usize::MAX {
                    spectra_rt::time::sleep(std::time::Duration::from_secs(trickle)).await;
                    let p = seed::PEOPLE[i % seed::PEOPLE.len()];
                    let date = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);
                    let raw = seed::plain(
                        p,
                        &to,
                        seed::SUBJECTS[(i + 3) % seed::LINES.len()],
                        seed::LINES[(i + 3) % seed::LINES.len()],
                        date,
                        &format!("trickle.{i}@fake.example"),
                        &[],
                    );
                    f.deliver("INBOX", &raw, &[]);
                }
            }));
        }
        let s = fake.serve_smtp(sl);
        let _ = s.await;
        Ok(())
    })
}
