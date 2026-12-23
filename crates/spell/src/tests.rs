use super::*;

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
    assert_eq!(c.misspelled("xx_XX", t).unwrap(), [[6, 11], [23, 32]]);
    assert!(c.misspelled("yy_YY", t).is_err());
    assert!(c.misspelled("../xx_XX", t).is_err());
}

#[test]
fn suggestions() {
    let d = dicts();
    let c = Checker::new(vec![d.path().into()], None);
    let s = c.suggest("xx_XX", "documnets").unwrap();
    assert_eq!(s.first().map(String::as_str), Some("documents"));
    assert!(
        c.suggest("xx_XX", "wrold")
            .unwrap()
            .contains(&"world".into())
    );
}

#[test]
fn personal_words_stick() {
    let d = dicts();
    let words = d.path().join("state/words.txt");
    let c = Checker::new(vec![d.path().into()], Some(words.clone()));
    assert_eq!(c.misspelled("xx_XX", "hello Okafor").unwrap().len(), 1);
    c.learn("Okafor").unwrap();
    assert!(c.misspelled("xx_XX", "hello Okafor").unwrap().is_empty());
    assert!(c.learn("two words").is_err());
    // Again, as after a restart: loaded with the list.
    let c = Checker::new(vec![d.path().into()], Some(words));
    assert!(c.misspelled("xx_XX", "hello Okafor").unwrap().is_empty());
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
    assert!(c.misspelled("de_XX", "Grüße").unwrap().is_empty());
    assert_eq!(c.misspelled("de_XX", "Grüsse").unwrap().len(), 1);
}
