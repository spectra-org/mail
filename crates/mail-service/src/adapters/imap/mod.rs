//! RemoteMail and Push over IMAP (async-imap): any server, and what Proton
//! Mail Bridge speaks. CONDSTORE when offered (flag changes since a
//! modseq), else a flag sweep; UIDVALIDITY changes reset a mailbox; IDLE
//! on a second session.

mod changes;
pub mod connect;
mod drafts;
mod idle;
mod labels;
mod manage;

use futures_util::TryStreamExt;
use spectra_mail_core::Config;
use spectra_mail_core::config::AccountConfig;
use spectra_rt::BoxFuture;

use crate::domain::draft::Op;
use crate::domain::mailbox::{LabelKind, Mailbox, Role, role_of};
use crate::ports::provider::Provider;
use crate::ports::push::Push;
use crate::ports::remote::{Capabilities, RemoteMail};
use crate::ports::send::Sender;
use crate::ports::{RemoteError, Result};
use connect::{ImapSession, error};
pub use idle::Idle;

/// How a provider shows an IMAP mailbox: (role, kind, shown name); None
/// leaves it out (Bridge's All Mail and Starred hold copies).
pub type Mapper = fn(&str, &[String]) -> Option<(Role, LabelKind, String)>;

/// Plain IMAP: every mailbox a folder, roles by SPECIAL-USE or name.
pub fn folders(path: &str, attrs: &[String]) -> Option<(Role, LabelKind, String)> {
    let name = path.rsplit(['/', '.']).next().unwrap_or(path).to_string();
    let role = role_of(path, attrs);
    let name = if role == Role::Inbox {
        "Inbox".into()
    } else {
        name
    };
    Some((role, LabelKind::Folder, name))
}

pub struct ImapRemote {
    pub(crate) s: ImapSession,
    pub(crate) caps: Capabilities,
    pub(crate) account: String,
    map: Mapper,
    /// Where the server keeps what it refused (Bridge: "Recovered
    /// Messages"); never shown, only our own drafts' copies are taken out.
    aside: Option<&'static str>,
}

impl ImapRemote {
    pub async fn open(
        account: &AccountConfig,
        secret: &str,
        map: Mapper,
        saves_sent: bool,
    ) -> Result<ImapRemote> {
        let server = account
            .imap
            .clone()
            .ok_or_else(|| RemoteError::Protocol("no IMAP server set".into()))?;
        let mut s =
            connect::login(&server, account.user(), secret, account.tls_cert.as_deref()).await?;
        let c = s.capabilities().await.map_err(error)?;
        let caps = Capabilities {
            condstore: c.has_str("CONDSTORE"),
            push: c.has_str("IDLE"),
            moves: c.has_str("MOVE"),
            saves_sent,
        };
        Ok(ImapRemote {
            s,
            caps,
            account: account.name.clone(),
            map,
            aside: None,
        })
    }

    /// The mailbox the server keeps refused messages in (see `tidy`).
    pub fn aside(mut self, mailbox: &'static str) -> Self {
        self.aside = Some(mailbox);
        self
    }

    async fn mailboxes_now(&mut self) -> Result<Vec<Mailbox>> {
        let names: Vec<_> = self
            .s
            .list(Some(""), Some("*"))
            .await
            .map_err(error)?
            .try_collect()
            .await
            .map_err(error)?;
        let mut out = Vec::new();
        for n in &names {
            let attrs: Vec<String> = n.attributes().iter().map(attr).collect();
            let Some((role, kind, name)) = (self.map)(n.name(), &attrs) else {
                continue;
            };
            out.push(Mailbox {
                account: self.account.clone(),
                path: n.name().to_string(),
                name,
                role,
                kind,
                selectable: !attrs.iter().any(|a| a.eq_ignore_ascii_case("\\Noselect")),
            });
        }
        Ok(out)
    }

    async fn apply_now(&mut self, op: &Op) -> Result<()> {
        match op {
            Op::Flags {
                mailbox,
                uids,
                seen,
                flagged,
            } => {
                self.s.select(mailbox).await.map_err(error)?;
                let set = uid_set(uids);
                for (on, flag) in [(seen, "\\Seen"), (flagged, "\\Flagged")] {
                    if let Some(on) = on {
                        let what = format!("{}FLAGS.SILENT ({flag})", if *on { "+" } else { "-" });
                        let _: Vec<_> = self
                            .s
                            .uid_store(&set, &what)
                            .await
                            .map_err(error)?
                            .try_collect()
                            .await
                            .map_err(error)?;
                    }
                }
                Ok(())
            }
            Op::Move { mailbox, uids, to } => {
                self.s.select(mailbox).await.map_err(error)?;
                let set = uid_set(uids);
                if self.caps.moves {
                    return self.s.uid_mv(&set, to).await.map_err(error);
                }
                self.s.uid_copy(&set, to).await.map_err(error)?;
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
                    .expunge()
                    .await
                    .map_err(error)?
                    .try_collect()
                    .await
                    .map_err(error)?;
                Ok(())
            }
            Op::SaveDraft {
                mailbox,
                message_id,
                raw,
            } => self.save_draft(mailbox, message_id, raw).await,
            Op::DropDraft {
                mailbox,
                message_id,
            } => self.drop_draft(mailbox, message_id).await,
            Op::Label {
                mailbox,
                uids,
                tag,
                on,
                message_ids,
            } => self.label(mailbox, uids, tag, *on, message_ids).await,
            Op::CreateBox { parts } => self.create_box(parts).await,
            Op::RenameBox { from, parts } => self.rename_box(from, parts).await,
            Op::DeleteBox { path } => self.delete_box(path).await,
            Op::Send { .. } => Err(RemoteError::Protocol("sending is the Sender's".into())),
        }
    }
}

fn attr(a: &async_imap::types::NameAttribute<'_>) -> String {
    use async_imap::types::NameAttribute as A;
    match a {
        A::NoInferiors => "\\Noinferiors".into(),
        A::NoSelect => "\\Noselect".into(),
        A::Marked => "\\Marked".into(),
        A::Unmarked => "\\Unmarked".into(),
        A::All => "\\All".into(),
        A::Archive => "\\Archive".into(),
        A::Drafts => "\\Drafts".into(),
        A::Flagged => "\\Flagged".into(),
        A::Junk => "\\Junk".into(),
        A::Sent => "\\Sent".into(),
        A::Trash => "\\Trash".into(),
        A::Extension(s) => s.to_string(),
        _ => String::new(),
    }
}

/// `1,2,3,7` → `1:3,7`.
pub fn uid_set(uids: &[u32]) -> String {
    let mut v = uids.to_vec();
    v.sort_unstable();
    v.dedup();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < v.len() {
        let mut j = i;
        while j + 1 < v.len() && v[j + 1] == v[j] + 1 {
            j += 1;
        }
        out.push(if i == j {
            v[i].to_string()
        } else {
            format!("{}:{}", v[i], v[j])
        });
        i = j + 1;
    }
    out.join(",")
}

impl RemoteMail for ImapRemote {
    fn capabilities(&self) -> Capabilities {
        self.caps
    }

    fn mailboxes(&mut self) -> BoxFuture<'_, Result<Vec<Mailbox>>> {
        Box::pin(self.mailboxes_now())
    }

    fn changes<'a>(
        &'a mut self,
        mailbox: &'a str,
        local: Option<crate::domain::sync::SyncState>,
        known: &'a [u32],
        bodies_since: i64,
    ) -> BoxFuture<'a, Result<crate::domain::sync::Changes>> {
        Box::pin(self.changes_now(mailbox, local, known, bodies_since))
    }

    fn body<'a>(
        &'a mut self,
        mailbox: &'a str,
        uid: u32,
    ) -> BoxFuture<'a, Result<Option<Vec<u8>>>> {
        Box::pin(async move {
            self.s.select(mailbox).await.map_err(error)?;
            let f: Vec<_> = self
                .s
                .uid_fetch(uid.to_string(), "(UID BODY.PEEK[])")
                .await
                .map_err(error)?
                .try_collect()
                .await
                .map_err(error)?;
            Ok(f.iter()
                .find(|f| f.uid == Some(uid))
                .and_then(|f| f.body().map(<[u8]>::to_vec)))
        })
    }

    fn apply<'a>(&'a mut self, op: &'a Op) -> BoxFuture<'a, Result<()>> {
        Box::pin(self.apply_now(op))
    }

    fn append<'a>(
        &'a mut self,
        mailbox: &'a str,
        raw: &'a [u8],
        seen: bool,
    ) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            let flags = seen.then_some("(\\Seen)");
            self.s
                .append(mailbox, flags, drafts::internal_date(raw).as_deref(), raw)
                .await
                .map_err(error)
        })
    }

    fn tidy<'a>(&'a mut self, drafts: &'a [String]) -> BoxFuture<'a, Result<usize>> {
        Box::pin(self.tidy_now(drafts))
    }

    fn logout(mut self: Box<Self>) -> BoxFuture<'static, ()> {
        Box::pin(async move {
            let _ = self.s.logout().await;
        })
    }
}

/// The `imap` provider: IMAP + SMTP on the servers the account names.
pub struct ImapProvider;

impl Provider for ImapProvider {
    fn kind(&self) -> &'static str {
        "imap"
    }

    fn rules(&self) -> crate::domain::mailbox::BoxRules {
        crate::domain::mailbox::BoxRules {
            folders: Some(""),
            labels: None,
            nest: true,
        }
    }

    fn settle(&self, account: &AccountConfig, _cfg: &Config) -> AccountConfig {
        crate::adapters::net::resolved(account)
    }

    fn connect<'a>(
        &'a self,
        account: &'a AccountConfig,
        secret: &'a str,
    ) -> BoxFuture<'a, Result<Box<dyn RemoteMail>>> {
        Box::pin(async move {
            let r = ImapRemote::open(account, secret, folders, false).await?;
            Ok(Box::new(r) as Box<dyn RemoteMail>)
        })
    }

    fn push<'a>(
        &'a self,
        account: &'a AccountConfig,
        secret: &'a str,
    ) -> BoxFuture<'a, Result<Option<Box<dyn Push>>>> {
        Box::pin(async move { Idle::open(account, secret).await })
    }

    fn sender(&self, account: &AccountConfig, secret: &str) -> Box<dyn Sender> {
        Box::new(crate::adapters::smtp::Smtp::new(account, secret))
    }
}

#[cfg(test)]
mod tests;
