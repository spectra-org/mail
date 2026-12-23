//! A client's requests. A host (a shell piece) may ask the counts and say
//! it shares a screen, nothing about mail itself.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use spectra_mail_core::protocol::{ClientMsg, Role, ServerMsg};

use super::prefs::Prefs;
use super::{Hub, accounts, mail};
use crate::content::adapt::Theme;
use crate::ports::chooser::Ask;
use crate::ports::store::MailStore;

fn done(seq: u64, r: Result<(), String>) -> Vec<ServerMsg> {
    vec![ServerMsg::Done {
        seq,
        error: r.err().unwrap_or_default(),
    }]
}

fn one(seq: u64, r: Result<ServerMsg, String>) -> Vec<ServerMsg> {
    match r {
        Ok(m) => vec![m],
        Err(e) => done(seq, Err(e)),
    }
}

pub async fn run(hub: &Arc<Hub>, role: Role, m: ClientMsg) -> Vec<ServerMsg> {
    if !role.sees_mail() {
        return match m {
            ClientMsg::Host { sharing } => {
                hub.sharing.store(sharing, Ordering::Relaxed);
                hub.recount();
                Vec::new()
            }
            ClientMsg::Sync { seq, .. } | ClientMsg::Status { seq } => done(seq, Ok(())),
            m => done(seq_of(&m), Err("not for a host".into())),
        };
    }
    match m {
        ClientMsg::Hello { .. } | ClientMsg::Quit => Vec::new(),
        ClientMsg::Host { .. } => Vec::new(),
        ClientMsg::Theme { surface, text } => {
            *hub.theme.lock().unwrap() = Theme::new(&surface, &text);
            Vec::new()
        }
        ClientMsg::Tree { seq } => {
            let (views, mailboxes) = mail::tree(hub);
            vec![ServerMsg::Tree {
                seq,
                views,
                mailboxes,
            }]
        }
        ClientMsg::List {
            seq,
            view,
            query,
            offset,
            limit,
        } => match mail::list(hub, &view, &query, offset, limit) {
            Ok((mut rows, total)) => {
                super::people::rows(hub, &mut rows).await;
                vec![ServerMsg::List {
                    seq,
                    view,
                    query,
                    rows,
                    total,
                }]
            }
            Err(e) => done(seq, Err(e)),
        },
        ClientMsg::Thread {
            seq,
            account,
            thread,
        } => {
            let mut messages = mail::thread(hub, &account, &thread).await;
            super::people::messages(hub, &mut messages).await;
            vec![ServerMsg::Thread {
                seq,
                account,
                thread,
                messages,
            }]
        }
        ClientMsg::Body {
            seq,
            id,
            original,
            remote,
        } => match mail::body(hub, &id, original, remote).await {
            Ok(body) => vec![ServerMsg::Body { seq, id, body }],
            Err(e) => done(seq, Err(e)),
        },
        ClientMsg::Attachment {
            seq,
            id,
            index,
            save,
        } => match super::files::attachment(hub, &id, index, save.as_deref()).await {
            Ok(p) => vec![ServerMsg::File {
                seq,
                path: p.display().to_string(),
            }],
            Err(e) => done(seq, Err(e)),
        },
        ClientMsg::Mark {
            seq,
            ids,
            read,
            flagged,
        } => done(seq, mail::mark(hub, &ids, read, flagged)),
        ClientMsg::Move {
            seq,
            ids,
            to,
            whole,
        } => done(
            seq,
            super::moves::move_to(hub, &super::moves::expand(hub, ids, whole), &to),
        ),
        ClientMsg::Label {
            seq,
            ids,
            label,
            on,
            whole,
        } => done(
            seq,
            super::labels::label(hub, &super::moves::expand(hub, ids, whole), &label, on),
        ),
        ClientMsg::Person { seq, address } => vec![ServerMsg::Person {
            seq,
            person: super::people::person(hub, &address).await,
        }],
        ClientMsg::Whom { seq, addresses } => vec![ServerMsg::Whom {
            seq,
            items: super::people::whom(hub, &addresses).await,
        }],
        ClientMsg::PersonAdd { seq, name, address } => one(
            seq,
            super::people::add(hub, &name, &address)
                .await
                .map(|id| ServerMsg::PersonAdded {
                    seq,
                    id,
                    created: true,
                }),
        ),
        ClientMsg::PersonAddTo { seq, id, address } => one(
            seq,
            super::people::add_to(hub, &id, &address)
                .await
                .map(|()| ServerMsg::PersonAdded {
                    seq,
                    id,
                    created: false,
                }),
        ),
        ClientMsg::PersonUndo {
            seq,
            id,
            address,
            created,
        } => done(seq, super::people::undo(hub, &id, &address, created).await),
        ClientMsg::PersonSearch { seq, query } => vec![ServerMsg::People {
            seq,
            items: super::people::search(hub, &query).await,
        }],
        ClientMsg::CreateBox {
            seq,
            account,
            kind,
            parent,
            name,
            label_ids,
        } => done(
            seq,
            super::boxes::create(hub, &account, &kind, &parent, &name, &label_ids),
        ),
        ClientMsg::RenameBox {
            seq,
            id,
            name,
            parent,
        } => done(
            seq,
            super::boxes::rename(hub, &id, &name, parent.as_deref()),
        ),
        ClientMsg::DeleteBox { seq, id } => done(seq, super::boxes::delete(hub, &id)),
        ClientMsg::Undo { seq } => done(seq, super::moves::undo(hub)),
        ClientMsg::Tabs { seq, view } => match super::categories::tabs(hub, &view) {
            Ok(unread) => vec![ServerMsg::Tabs { seq, view, unread }],
            Err(e) => done(seq, Err(e)),
        },
        ClientMsg::Categorize { seq, ids, category } => {
            done(seq, super::categories::categorize(hub, ids, &category))
        }
        ClientMsg::Send { seq, draft } => {
            let d = super::recipients::resolve(hub, &draft).await;
            let r = super::compose::send(hub, &d);
            if r.is_ok() {
                super::recipients::used(hub, &d);
            }
            done(seq, r)
        }
        // Off the runtime's thread: the first use loads a dictionary.
        ClientMsg::Spell { seq, text } => {
            let h = hub.clone();
            one(
                seq,
                blocking(move || super::spelling::spell(&h, seq, &text)).await,
            )
        }
        ClientMsg::Suggest { seq, word } => {
            let h = hub.clone();
            one(
                seq,
                blocking(move || super::spelling::suggest(&h, seq, &word)).await,
            )
        }
        ClientMsg::LearnWord { seq, word } => {
            let h = hub.clone();
            done(seq, blocking(move || h.spell.learn(&word)).await)
        }
        ClientMsg::Complete { seq, query } => vec![ServerMsg::Completions {
            seq,
            items: super::recipients::complete(hub, &query).await,
        }],
        ClientMsg::Expand { seq, group } => match super::recipients::expand(hub, &group).await {
            Ok(expanded) => vec![ServerMsg::Expanded { seq, expanded }],
            Err(e) => done(seq, Err(e)),
        },
        ClientMsg::SaveDraft { seq, draft } => match super::compose::save_draft(
            hub,
            &crate::domain::draft::groups::resolve(&draft, &Default::default()),
        ) {
            Ok((draft_id, id)) => vec![ServerMsg::DraftSaved { seq, draft_id, id }],
            Err(e) => done(seq, Err(e)),
        },
        ClientMsg::DiscardDraft {
            seq,
            account,
            draft_id,
        } => done(seq, super::compose::discard_draft(hub, &account, &draft_id)),
        ClientMsg::OpenDraft { seq, id } => match super::compose::open_draft(hub, &id).await {
            Ok(draft) => vec![ServerMsg::DraftOf { seq, draft }],
            Err(e) => done(seq, Err(e)),
        },
        ClientMsg::Contacts { seq, prefix } => {
            let contacts = hub
                .store
                .lock()
                .unwrap()
                .contacts(&prefix, 8)
                .into_iter()
                .map(|(n, a)| {
                    if n.is_empty() {
                        a
                    } else {
                        format!("{n} <{a}>")
                    }
                })
                .collect();
            vec![ServerMsg::Contacts { seq, contacts }]
        }
        ClientMsg::Sync { seq, account } => {
            for l in hub.accounts.lock().unwrap().iter() {
                if account.is_empty() || l.name == account {
                    l.wake.notify_one();
                }
            }
            done(seq, Ok(()))
        }
        ClientMsg::Discover { seq, address } => {
            let ispdb = hub.config().discover.ispdb;
            match crate::adapters::discover::discover(&address, hub.lookup.as_ref(), ispdb).await {
                Some(found) => vec![ServerMsg::Found { seq, found }],
                None => done(seq, Err("that is not a mail address".into())),
            }
        }
        ClientMsg::AddAccount {
            seq,
            account,
            password,
        } => done(seq, accounts::add(hub, account, password).await),
        ClientMsg::RemoveAccount { seq, name } => done(seq, accounts::remove(hub, &name).await),
        ClientMsg::SignIn {
            seq,
            account,
            name,
            password,
        } => super::steps::start(hub, seq, account, &name, password).await,
        ClientMsg::SignInAnswer {
            seq,
            name,
            code,
            second_password,
        } => super::steps::answer(hub, seq, &name, code, second_password).await,
        ClientMsg::SignInAbort { seq, name } => {
            super::steps::abort(hub, &name).await;
            done(seq, Ok(()))
        }
        ClientMsg::TestAccount {
            seq,
            account,
            name,
            password,
        } => vec![ServerMsg::Checked {
            seq,
            check: super::signin::test(hub, account, &name, password).await,
        }],
        ClientMsg::LoginAccount {
            seq,
            name,
            password,
        } => done(seq, super::signin::login(hub, &name, password).await),
        ClientMsg::LogoutAccount { seq, name } => {
            done(seq, super::signin::logout(hub, &name).await)
        }
        ClientMsg::AllowRemote { seq, sender, allow } => {
            let mut p = hub.prefs.lock().unwrap();
            Prefs::toggle(&mut p.remote, &sender, allow);
            p.save();
            done(seq, Ok(()))
        }
        ClientMsg::Original { seq, sender, on } => {
            let mut p = hub.prefs.lock().unwrap();
            Prefs::toggle(&mut p.original, &sender, on);
            p.save();
            done(seq, Ok(()))
        }
        ClientMsg::Adapt { seq, sender, on } => {
            let mut p = hub.prefs.lock().unwrap();
            p.choose_adapt(&sender, on);
            p.save();
            done(seq, Ok(()))
        }
        ClientMsg::SetPref { seq, key, value } => {
            let r = hub.prefs.lock().unwrap().set(&key, value);
            hub.recount();
            done(seq, r)
        }
        ClientMsg::Show {
            seq,
            view,
            compose,
            new,
        } => {
            hub.show(ServerMsg::Show {
                view,
                compose,
                new,
                open: None,
            });
            done(seq, Ok(()))
        }
        ClientMsg::Status { seq } => done(seq, Ok(())),
        ClientMsg::Pick {
            seq,
            kind,
            title,
            name,
            folder,
            parent,
        } => {
            let ask = Ask {
                kind,
                title,
                name,
                folder,
                parent,
            };
            vec![super::pick::run(hub, seq, ask).await]
        }
    }
}

fn seq_of(m: &ClientMsg) -> u64 {
    serde_json::to_value(m)
        .ok()
        .and_then(|v| v.get("seq").and_then(serde_json::Value::as_u64))
        .unwrap_or(0)
}

async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    spectra_rt::spawn_blocking(f)
        .await
        .unwrap_or_else(|_| Err("spellcheck failed".into()))
}
