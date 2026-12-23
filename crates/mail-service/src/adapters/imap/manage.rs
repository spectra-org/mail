//! Folders and labels made, renamed and deleted (M24): CREATE, RENAME and
//! DELETE, the path joined with the delimiter the server names (Bridge:
//! `/`, and its `Folders/…`, `Labels/…` become Proton's).

use futures_util::TryStreamExt;

use super::ImapRemote;
use super::connect::error;
use crate::ports::Result;

impl ImapRemote {
    /// The server's hierarchy delimiter (`LIST "" ""`), `/` when it has none.
    async fn delimiter(&mut self) -> Result<String> {
        let names: Vec<_> = self
            .s
            .list(Some(""), Some(""))
            .await
            .map_err(error)?
            .try_collect()
            .await
            .map_err(error)?;
        Ok(names
            .first()
            .and_then(|n| n.delimiter())
            .unwrap_or("/")
            .to_string())
    }

    pub(super) async fn create_box(&mut self, parts: &[String]) -> Result<()> {
        let path = parts.join(&self.delimiter().await?);
        self.s.create(&path).await.map_err(error)
    }

    pub(super) async fn rename_box(&mut self, from: &str, parts: &[String]) -> Result<()> {
        let to = parts.join(&self.delimiter().await?);
        self.s.rename(from, &to).await.map_err(error)
    }

    pub(super) async fn delete_box(&mut self, path: &str) -> Result<()> {
        self.s.delete(path).await.map_err(error)
    }
}
