//! Sync state per mailbox and what one sync brings (M5): new messages,
//! changed flags, removed ones. UIDVALIDITY changing means the mailbox is
//! new to us: drop what we have of it and fetch again.

use super::message::{Envelope, Flags};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SyncState {
    pub uidvalidity: u32,
    /// The next UID the server will give: everything below it was seen.
    pub uidnext: u32,
    /// CONDSTORE's HIGHESTMODSEQ (0: the server has none).
    pub modseq: u64,
}

/// How to bring a mailbox up to date.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    /// Unknown or reset (UIDVALIDITY changed): everything again.
    Full,
    /// New UIDs from `from_uid`, flag changes since `modseq` (0: every
    /// flag again), and which known UIDs are gone.
    Since { from_uid: u32, modseq: u64 },
    /// Nothing changed (same UIDNEXT and modseq, CONDSTORE servers only).
    Nothing,
}

pub fn plan(local: Option<SyncState>, remote: SyncState) -> Plan {
    match local {
        None => Plan::Full,
        Some(l) if l.uidvalidity != remote.uidvalidity => Plan::Full,
        Some(l)
            if remote.modseq > 0 && l.modseq == remote.modseq && l.uidnext == remote.uidnext =>
        {
            Plan::Nothing
        }
        Some(l) => Plan::Since {
            from_uid: l.uidnext.max(1),
            modseq: if remote.modseq > 0 { l.modseq } else { 0 },
        },
    }
}

/// What one sync of a mailbox found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Changes {
    pub state: SyncState,
    /// Everything known of the mailbox is stale (UIDVALIDITY changed).
    pub reset: bool,
    /// New messages, with their raw body when it was fetched.
    pub added: Vec<(Envelope, Option<Vec<u8>>)>,
    pub flags: Vec<(u32, Flags)>,
    /// UIDs gone from the mailbox.
    pub removed: Vec<u32>,
}

impl Changes {
    pub fn is_empty(&self) -> bool {
        !self.reset && self.added.is_empty() && self.flags.is_empty() && self.removed.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: u32, n: u32, m: u64) -> SyncState {
        SyncState {
            uidvalidity: v,
            uidnext: n,
            modseq: m,
        }
    }

    #[test]
    fn plans() {
        assert_eq!(plan(None, s(1, 10, 0)), Plan::Full);
        assert_eq!(plan(Some(s(1, 5, 0)), s(2, 10, 0)), Plan::Full);
        assert_eq!(
            plan(Some(s(1, 5, 0)), s(1, 10, 0)),
            Plan::Since {
                from_uid: 5,
                modseq: 0
            }
        );
        assert_eq!(plan(Some(s(1, 5, 7)), s(1, 5, 7)), Plan::Nothing);
        assert_eq!(
            plan(Some(s(1, 5, 7)), s(1, 5, 9)),
            Plan::Since {
                from_uid: 5,
                modseq: 7
            }
        );
    }
}
