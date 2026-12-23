//! Spellcheck in compose: misspelled ranges, suggestions, the personal
//! dictionary and the picked language, all kept over a restart.

use std::sync::Arc;

use spectra_mail_core::config::Config;
use spectra_mail_core::protocol::{ClientMsg, Role, ServerMsg};
use spectra_secret::FakeStore;

use super::harness::*;

async fn bad(l: &mut spectra_servicekit::link::Link, seq: u64, text: &str) -> Vec<[u32; 2]> {
    let m = ClientMsg::Spell {
        seq,
        text: text.into(),
    };
    ask(l, m, |m| match m {
        ServerMsg::Spelled { seq: s, bad } if s == seq => Some(bad),
        _ => None,
    })
    .await
}

#[spectra_rt::test]
async fn misspellings_suggestions_and_own_words() {
    let dir = tempfile::tempdir().unwrap();
    let secrets = Arc::new(FakeStore::default());
    let mut cfg = Config::default();
    cfg.compose.spellcheck = vec!["xx_XX".into(), "yy_YY".into()];
    let r = start(dir.path(), cfg.clone(), secrets.clone()).await;
    let (mut app, st) = client(dir.path(), Role::App).await;
    assert_eq!(st.spell.languages, ["xx_XX", "yy_YY"]);
    assert_eq!(st.spell.installed, ["xx_XX", "yy_YY"]);
    let text = "Hello Welt wrold, Okafor\n> wrold";
    assert_eq!(bad(&mut app, 1, text).await, [[11, 16], [18, 24]]);
    let words = ask(
        &mut app,
        ClientMsg::Suggest {
            seq: 2,
            word: "wrold".into(),
        },
        |m| match m {
            ServerMsg::Suggestions { words, .. } => Some(words),
            _ => None,
        },
    )
    .await;
    assert_eq!(words.first().map(String::as_str), Some("world"));
    let learn = ClientMsg::LearnWord {
        seq: 3,
        word: "Okafor".into(),
    };
    assert_eq!(done(&mut app, learn, 3).await, "");
    stop(app, r).await;
    // Again: the own word is still known.
    let r = start(dir.path(), cfg, secrets).await;
    let (mut app, _) = client(dir.path(), Role::App).await;
    assert_eq!(bad(&mut app, 1, text).await, [[11, 16]]);
    stop(app, r).await;
}

#[spectra_rt::test]
async fn no_dictionary_for_any_configured_language_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = Config::default();
    cfg.compose.spellcheck = vec!["zz_ZZ".into()];
    let r = start(dir.path(), cfg, Arc::new(FakeStore::default())).await;
    let (mut app, st) = client(dir.path(), Role::App).await;
    assert_eq!(st.spell.languages, ["zz_ZZ"]);
    assert!(st.spell.installed.iter().all(|l| l != "zz_ZZ"));
    let m = ClientMsg::Spell {
        seq: 4,
        text: "hello".into(),
    };
    assert_ne!(done(&mut app, m, 4).await, "");
    stop(app, r).await;
}
