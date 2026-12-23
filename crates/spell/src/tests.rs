use super::*;

fn l(s: &str) -> Vec<String> {
    vec![s.into()]
}

/// A tiny Hunspell dictionary `xx_XX` in a temp dir.
fn dicts() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("xx_XX.aff"),
        "SET UTF-8\nTRY esianrtolcdugmphbyfvkwz'\n",
    )
    .unwrap();
    std::fs::write(
        d.path().join("xx_XX.dic"),
        "6\nhello\nworld\nthe\ndocuments\nrecommendation\nbring\n",
    )
    .unwrap();
    std::fs::write(d.path().join("half.dic"), "1\nx\n").unwrap();
    d
}

#[test]
fn misspelled_ranges() {
    let d = dicts();
    let c = Checker::new(vec![d.path().into()], None);
    assert_eq!(
        c.languages(),
        ["xx_XX"],
        "a .dic without its .aff is no language"
    );
    let t = "Hello wrold, bring the documnets\n> the wrold\nthe https://wrold.example";
    assert_eq!(c.misspelled(&l("xx_XX"), t).unwrap(), [[6, 11], [23, 32]]);
    assert!(c.misspelled(&l("yy_YY"), t).is_err());
    assert!(c.misspelled(&l("../xx_XX"), t).is_err());
}

#[test]
fn suggestions() {
    let d = dicts();
    let c = Checker::new(vec![d.path().into()], None);
    let s = c.suggest(&l("xx_XX"), "documnets").unwrap();
    assert_eq!(s.first().map(String::as_str), Some("documents"));
    assert!(
        c.suggest(&l("xx_XX"), "wrold")
            .unwrap()
            .contains(&"world".into())
    );
}

#[test]
fn personal_words_stick() {
    let d = dicts();
    let words = d.path().join("state/words.txt");
    let c = Checker::new(vec![d.path().into()], Some(words.clone()));
    assert_eq!(c.misspelled(&l("xx_XX"), "hello Okafor").unwrap().len(), 1);
    c.learn("Okafor").unwrap();
    assert!(
        c.misspelled(&l("xx_XX"), "hello Okafor")
            .unwrap()
            .is_empty()
    );
    assert!(c.learn("two words").is_err());
    // Again, as after a restart: loaded with the list.
    let c = Checker::new(vec![d.path().into()], Some(words));
    assert!(
        c.misspelled(&l("xx_XX"), "hello Okafor")
            .unwrap()
            .is_empty()
    );
}

#[test]
fn the_search_path_starts_with_the_given_dirs() {
    // SAFETY: tests of this crate read no other variable concurrently.
    unsafe { std::env::set_var("SPECTRA_SPELL_TEST_DIRS", "/a:/b") };
    let p = search_path("SPECTRA_SPELL_TEST_DIRS");
    assert_eq!(&p[..2], [PathBuf::from("/a"), PathBuf::from("/b")]);
    assert!(p.contains(&PathBuf::from("/usr/share/hunspell")));
}

#[test]
fn latin1_dictionaries_are_read() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("de_XX.aff"), b"SET ISO8859-1\nTRY esianrt\n").unwrap();
    // "Grüße" in ISO 8859-1.
    std::fs::write(d.path().join("de_XX.dic"), b"1\nGr\xfc\xdfe\n").unwrap();
    let c = Checker::new(vec![d.path().into()], None);
    assert!(c.misspelled(&l("de_XX"), "Grüße").unwrap().is_empty());
    assert_eq!(c.misspelled(&l("de_XX"), "Grüsse").unwrap().len(), 1);
}

/// `xx_XX` plus `yy_YY`, which knows "Welt", "wolrd" and "hallo".
fn two() -> tempfile::TempDir {
    let d = dicts();
    std::fs::write(d.path().join("yy_YY.aff"), "SET UTF-8\nTRY esianrtolcd\n").unwrap();
    std::fs::write(d.path().join("yy_YY.dic"), "3\nWelt\nwolrd\nhallo\n").unwrap();
    d
}

#[test]
fn a_word_is_fine_in_any_language() {
    let d = two();
    let c = Checker::new(vec![d.path().into()], None);
    let both = vec!["xx_XX".to_string(), "yy_YY".to_string()];
    let t = "hello Welt hallo zzzz";
    assert_eq!(c.misspelled(&l("xx_XX"), t).unwrap().len(), 3);
    assert_eq!(c.misspelled(&both, t).unwrap(), [[17, 21]]);
    // A language without a dictionary is skipped while another loads.
    let with_missing = vec!["zz_ZZ".to_string(), "yy_YY".to_string()];
    assert_eq!(
        c.misspelled(&with_missing, "Welt hello").unwrap(),
        [[5, 10]]
    );
    assert!(c.misspelled(&l("zz_ZZ"), t).is_err());
    assert!(c.misspelled(&[], t).is_err());
}

#[test]
fn suggestions_are_merged_and_deduped() {
    let d = two();
    let c = Checker::new(vec![d.path().into()], None);
    let both = vec!["xx_XX".to_string(), "yy_YY".to_string()];
    let s = c.suggest(&both, "wrold").unwrap();
    assert!(
        s.contains(&"world".into()) && s.contains(&"wolrd".into()),
        "{s:?}"
    );
    let mut u = s.clone();
    u.sort();
    u.dedup();
    assert_eq!(u.len(), s.len());
    assert!(s.iter().position(|w| w == "wolrd").unwrap() <= 1, "{s:?}");
}
