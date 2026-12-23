use super::*;

#[test]
fn own_file_and_spectra_table() {
    let c = file::parse_mail_toml(
        "[sync]\nbodies_days = 30\n[proton]\nbridge = \"run\"\n[window]\nsidebar = \"rail\"\n\
         [[accounts]]\nname = \"work\"\naddress = \"me@work.example\"\nimap = { host = \"imap.work.example\", port = 993 }\n\
         smtp = { host = \"smtp.work.example\", port = 465 }\npassword_file = \"/run/secrets/work\"\n",
    )
    .unwrap();
    assert!(c.enable && c.enable_set);
    assert_eq!(c.sync.bodies_days, 30);
    assert_eq!(c.proton.bridge, Bridge::Run);
    assert_eq!(c.window.sidebar, Sidebar::Rail);
    assert_eq!(c.accounts[0].user(), "me@work.example");
    let c = file::parse_spectra_toml("[mail.html]\nlook = \"original\"\n").unwrap();
    assert!(!c.enable && !c.enable_set);
    assert_eq!(c.html.look, HtmlLook::Original);
    assert_eq!(
        c.proton.bridge,
        Bridge::Run,
        "Mail starts Bridge for its Proton accounts unless told to find one (M12)"
    );
    assert_eq!(c.sync.bodies_days, 90);
    assert!(c.discover.ispdb);
    assert!(!c.html.dim_images);
    assert_eq!(c.html.designed, DesignedLook::Adapted);
    let c = file::parse_spectra_toml("[mail.html]\ndesigned = \"card\"\n").unwrap();
    assert_eq!(c.html.designed, DesignedLook::Card);
}

#[test]
fn bad_values_are_refused() {
    let e = |t: &str| format!("{:#}", file::parse_mail_toml(t).unwrap_err());
    assert!(e("[sync]\nbodies_days = 0\n").contains("1-3650"));
    assert!(e("[[accounts]]\nname = \"a b\"\naddress = \"x@y\"\n").contains("name"));
    assert!(
        e("[[accounts]]\nname = \"a\"\naddress = \"x\"\nkind = \"proton\"\n").contains("address")
    );
    assert!(e("[[accounts]]\nname = \"a\"\naddress = \"x@y\"\n").contains("[imap]"));
    assert!(
        e("[[accounts]]\nname = \"a\"\naddress = \"x@y\"\nimap = { host = \"far.example\", port = 143, security = \"none\" }\nsmtp = { host = \"far.example\", port = 25 }\n")
            .contains("127.0.0.1")
    );
    assert!(e("[[views]]\nname = \"x\"\n").contains("query"));
    assert!(e("nope = 1\n").starts_with("mail: "));
}

#[test]
fn spellcheck_one_language_or_a_list() {
    let c = file::parse_mail_toml("[compose]\nspellcheck = \"de_DE\"\n").unwrap();
    assert_eq!(c.compose.spellcheck, ["de_DE"]);
    let c =
        file::parse_mail_toml("[compose]\nspellcheck = [\"de_DE\", \" en_US \", \"\"]\n").unwrap();
    assert_eq!(c.compose.spellcheck, ["de_DE", "en_US"]);
    let c = file::parse_mail_toml("").unwrap();
    assert!(c.compose.spellcheck.is_empty(), "the system's");
    assert!(
        file::parse_mail_toml(
            "[[accounts]]\nname = \"w\"\naddress = \"a@b.example\"\nspellcheck = \"de_DE\"\n"
        )
        .is_err(),
        "no spellcheck per account"
    );
}

#[test]
fn the_window_decorations_default_to_auto() {
    assert_eq!(Config::default().window.decorations, Decorations::Auto);
    let c = file::parse_mail_toml("[window]\ndecorations = \"system\"\n").unwrap();
    assert_eq!(c.window.decorations, Decorations::System);
    assert!(file::parse_mail_toml("[window]\ndecorations = \"both\"\n").is_err());
}
