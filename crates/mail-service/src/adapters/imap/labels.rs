//! Labels over IMAP (M15): a label is a mailbox holding a copy of each
//! labelled mail (Bridge's `Labels/x`). On: UID COPY into it (Bridge turns
//! that into Proton's label call); off: its copies, found by Message-ID,
//! deleted with UID EXPUNGE (Bridge's unlabel).

use super::connect::error;
use super::{ImapRemote, uid_set};
use crate::ports::Result;

impl ImapRemote {
    pub(super) async fn label(
        &mut self,
        mailbox: &str,
        uids: &[u32],
        tag: &str,
        on: bool,
        message_ids: &[String],
    ) -> Result<()> {
        if on {
            if uids.is_empty() {
                return Ok(());
            }
            self.s.select(mailbox).await.map_err(error)?;
            return self.s.uid_copy(&uid_set(uids), tag).await.map_err(error);
        }
        let mut gone = Vec::new();
        for id in message_ids {
            gone.extend(self.copies(tag, id).await?);
        }
        gone.sort_unstable();
        gone.dedup();
        self.delete(tag, &gone).await
    }
}
