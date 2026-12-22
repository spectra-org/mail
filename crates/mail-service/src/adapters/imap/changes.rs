//! One mailbox brought up to date: new mail (headers, bodies of recent
//! mail), changed flags, removed mail; UIDVALIDITY resets.

use std::collections::HashSet;

use async_imap::types::{Fetch, Flag};
use futures_util::TryStreamExt;

use super::connect::error;
use super::{ImapRemote, uid_set};
use crate::domain::message::{Envelope, Flags, parse, parse::snippet};
use crate::domain::sync::{Changes, Plan, SyncState, plan};
use crate::ports::Result;

fn flags(f: &Fetch) -> Flags {
    let mut out = Flags::default();
    for x in f.flags() {
        match x {
            Flag::Seen => out.seen = true,
            Flag::Flagged => out.flagged = true,
            Flag::Answered => out.answered = true,
            Flag::Draft => out.draft = true,
            _ => {}
        }
    }
    out
}

/// An envelope from a fetched header (and the body, when it came along).
pub fn envelope(
    account: &str,
    mailbox: &str,
    uid: u32,
    f: Flags,
    size: u32,
    header: &[u8],
    body: Option<&[u8]>,
) -> Envelope {
    let p = parse(body.unwrap_or(header)).unwrap_or_default();
    let message_id = if p.message_id.is_empty() {
        format!("{account}.{mailbox}.{uid}@spectra-mail.invalid")
    } else {
        p.message_id.clone()
    };
    Envelope {
        account: account.into(),
        mailbox: mailbox.into(),
        uid,
        message_id,
        in_reply_to: p.in_reply_to.clone(),
        references: p.references.clone(),
        from: p.from.clone(),
        to: p.to.clone(),
        cc: p.cc.clone(),
        subject: p.subject.clone(),
        date: p.date,
        flags: f,
        size,
        attachments: body.is_some() && !p.attachments.is_empty(),
        bulk: p.bulk,
        snippet: if body.is_some() {
            snippet(&p.text, 160)
        } else {
            String::new()
        },
        thread_hint: None,
    }
}

impl ImapRemote {
    async fn fetch(&mut self, set: &str, items: &str) -> Result<Vec<Fetch>> {
        self.s
            .uid_fetch(set, items)
            .await
            .map_err(error)?
            .try_collect()
            .await
            .map_err(error)
    }

    pub(super) async fn changes_now(
        &mut self,
        mailbox: &str,
        local: Option<SyncState>,
        known: &[u32],
        bodies_since: i64,
    ) -> Result<Changes> {
        let m = if self.caps.condstore {
            self.s.select_condstore(mailbox).await
        } else {
            self.s.select(mailbox).await
        }
        .map_err(error)?;
        let remote = SyncState {
            uidvalidity: m.uid_validity.unwrap_or(0),
            uidnext: m.uid_next.unwrap_or(0),
            modseq: if self.caps.condstore {
                m.highest_modseq.unwrap_or(0)
            } else {
                0
            },
        };
        let mut c = Changes {
            state: remote,
            ..Default::default()
        };
        let p = plan(local, remote);
        let from = match p {
            Plan::Nothing => return Ok(c),
            Plan::Full => {
                c.reset = local.is_some();
                1
            }
            Plan::Since { from_uid, .. } => from_uid,
        };
        if m.exists == 0 {
            c.removed = if c.reset { Vec::new() } else { known.to_vec() };
            return Ok(c);
        }
        let new = self
            .fetch(
                &format!("{from}:*"),
                "(UID FLAGS RFC822.SIZE BODY.PEEK[HEADER])",
            )
            .await?;
        let mut want_body = Vec::new();
        for f in new.iter().filter(|f| f.uid.is_some_and(|u| u >= from)) {
            let uid = f.uid.unwrap_or(0);
            let e = envelope(
                &self.account,
                mailbox,
                uid,
                flags(f),
                f.size.unwrap_or(0),
                f.header().unwrap_or_default(),
                None,
            );
            if e.date >= bodies_since {
                want_body.push(uid);
            }
            c.added.push((e, None));
        }
        if !want_body.is_empty() {
            for f in self
                .fetch(&uid_set(&want_body), "(UID BODY.PEEK[])")
                .await?
            {
                let (Some(uid), Some(body)) = (f.uid, f.body()) else {
                    continue;
                };
                if let Some((e, raw)) = c.added.iter_mut().find(|(e, _)| e.uid == uid) {
                    let header_only = e.clone();
                    *e = envelope(
                        &self.account,
                        mailbox,
                        uid,
                        header_only.flags,
                        header_only.size,
                        &[],
                        Some(body),
                    );
                    *raw = Some(body.to_vec());
                }
            }
        }
        if let Plan::Since { from_uid, modseq } = p {
            if from_uid > 1 {
                let flagged = if modseq > 0 {
                    self.fetch("1:*", &format!("(UID FLAGS) (CHANGEDSINCE {modseq})"))
                        .await?
                } else {
                    self.fetch(&format!("1:{}", from_uid - 1), "(UID FLAGS)")
                        .await?
                };
                c.flags = flagged
                    .iter()
                    .filter_map(|f| Some((f.uid?, flags(f))))
                    .filter(|(u, _)| *u < from_uid)
                    .collect();
            }
            let present: HashSet<u32> = self.s.uid_search("ALL").await.map_err(error)?;
            c.removed = known
                .iter()
                .copied()
                .filter(|u| !present.contains(u))
                .collect();
        }
        Ok(c)
    }
}
