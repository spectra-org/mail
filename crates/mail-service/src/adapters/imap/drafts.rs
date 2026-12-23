//! Drafts over IMAP: a new version is APPENDed to Drafts (`\Draft`), then
//! the older copies (found by Message-ID) are deleted with UID EXPUNGE, so
//! the server never holds two. Bridge turns an APPEND to Drafts into a
//! Proton draft and an expunge there into a delete.

use futures_util::TryStreamExt;

use super::connect::error;
use super::{ImapRemote, uid_set};
use crate::ports::Result;

impl ImapRemote {
    pub(super) async fn copies(&mut self, mailbox: &str, message_id: &str) -> Result<Vec<u32>> {
        self.s.select(mailbox).await.map_err(error)?;
        let q = format!("HEADER Message-ID \"<{}>\"", message_id.replace('"', ""));
        let found = self.s.uid_search(&q).await.map_err(error)?;
        Ok(found.into_iter().collect())
    }

    pub(super) async fn delete(&mut self, mailbox: &str, uids: &[u32]) -> Result<()> {
        if uids.is_empty() {
            return Ok(());
        }
        self.s.select(mailbox).await.map_err(error)?;
        let set = uid_set(uids);
        let _: Vec<_> = self
            .s
            .uid_store(&set, "+FLAGS.SILENT (\\Deleted)")
            .await
            .map_err(error)?
            .try_collect()
            .await
            .map_err(error)?;
        let _: Vec<_> = self
            .s
            .uid_expunge(&set)
            .await
            .map_err(error)?
            .try_collect()
            .await
            .map_err(error)?;
        Ok(())
    }

    pub(super) async fn save_draft(
        &mut self,
        mailbox: &str,
        message_id: &str,
        raw: &[u8],
    ) -> Result<()> {
        let old = self.copies(mailbox, message_id).await?;
        self.s
            .append(mailbox, Some("(\\Draft \\Seen)"), None, raw)
            .await
            .map_err(error)?;
        self.delete(mailbox, &old).await
    }

    pub(super) async fn drop_draft(&mut self, mailbox: &str, message_id: &str) -> Result<()> {
        let old = self.copies(mailbox, message_id).await?;
        self.delete(mailbox, &old).await
    }
}
