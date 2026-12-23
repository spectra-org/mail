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
            .append(
                mailbox,
                Some("(\\Draft \\Seen)"),
                internal_date(raw).as_deref(),
                raw,
            )
            .await
            .map_err(error)?;
        self.delete(mailbox, &old).await
    }

    /// Our drafts' copies in the server's box for refused messages go
    /// (STORE \Deleted + UID EXPUNGE; Gluon deletes there locally, it
    /// never uploads). Anything else in it stays: not ours.
    pub(super) async fn tidy_now(&mut self, drafts: &[String]) -> Result<usize> {
        let Some(aside) = self.aside else {
            return Ok(0);
        };
        if drafts.is_empty() {
            return Ok(0);
        }
        // No such box, or an empty one: nothing to do.
        match self.s.select(aside).await {
            Ok(m) if m.exists > 0 => {}
            Ok(_) | Err(async_imap::error::Error::No(_)) => return Ok(0),
            Err(e) => return Err(error(e)),
        }
        let mut uids = Vec::new();
        for id in drafts {
            uids.extend(self.copies(aside, id).await?);
        }
        uids.sort_unstable();
        uids.dedup();
        self.delete(aside, &uids).await?;
        Ok(uids.len())
    }

    pub(super) async fn drop_draft(&mut self, mailbox: &str, message_id: &str) -> Result<()> {
        let old = self.copies(mailbox, message_id).await?;
        self.delete(mailbox, &old).await
    }
}

/// The message's own Date as an APPEND date (`"23-Dec-2026 12:01:48
/// +0100"`); without one the server picks (Bridge logs year 1 then).
pub(super) fn internal_date(raw: &[u8]) -> Option<String> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let d = *mail_parser::MessageParser::new()
        .parse_headers(raw)?
        .date()?;
    let month = MONTHS.get(usize::from(d.month).checked_sub(1)?)?;
    Some(format!(
        "\"{:02}-{month}-{:04} {:02}:{:02}:{:02} {}{:02}{:02}\"",
        d.day,
        d.year,
        d.hour,
        d.minute,
        d.second,
        if d.tz_before_gmt { '-' } else { '+' },
        d.tz_hour,
        d.tz_minute
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_append_date_is_the_mails() {
        let raw = b"Date: Wed, 23 Dec 2026 12:01:48 +0100\r\nSubject: x\r\n\r\nhi";
        assert_eq!(
            super::internal_date(raw).as_deref(),
            Some("\"23-Dec-2026 12:01:48 +0100\"")
        );
        assert_eq!(super::internal_date(b"Subject: x\r\n\r\nhi"), None);
    }
}
