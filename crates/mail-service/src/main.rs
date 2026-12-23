use spectra_mail::{cli, service};

const USAGE: &str = "\
spectra-mail: many mail accounts at once (IMAP/SMTP, Proton through Bridge)

  serve                       the service (the home-manager unit runs it)
  status [--json]             accounts, their state, unread counts
  sync [account]              fetch now
  list [view] [query]         a view's conversations (unified:inbox, unread,
                              flagged, unified:sent, <account>/<folder>, view:<n>)
  search <query>              every account: from: to: subject: is:unread
                              is:flagged has:attachment in: account: after: before:
  add <address> [name]        add an account (autodetect, then the password)
  remove <account>            remove an account the window added
  compose [--to <address>]… [--group <id>] [mailto:…]
                              the window with a new mail (to them, to a
                              group of Contacts, or what a mailto: URL says)
  app [open|toggle|close|quit] [mailto:…]
                              the window (with a mailto: URL: a new mail)
  quit                        stop the service
  config check <file>        load a mail.toml as the service would (exit 1 if not)
  wait-keyring                return once the keyring is unlocked (never
                              asks to unlock it; at once without one)";

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        println!("{USAGE}");
        return Ok(());
    };
    match cmd {
        "help" | "-h" | "--help" => {
            println!("{USAGE}");
            Ok(())
        }
        // The desktop entry: `app open %u`, the mail handler of mailto: links.
        "app" => match cli::mailto_in(&args) {
            Some(url) => run_cli("compose", std::slice::from_ref(url)),
            None => spectra_qsapp::Args::parse(args[1..].to_vec()).and_then(cli::app::run),
        },
        // The login units' ExecStart before the services (nix/home/mail.nix).
        // Build time (nix/home/mail.nix): checks a mail.toml, no service.
        "config" => cli::config::run(&args[1..]),
        "wait-keyring" => spectra_rt::block_on(cli::keyring::run()),
        "serve" => spectra_rt::block_on(service::serve(service::Opts::session(cli::socket()?))),
        _ => run_cli(cmd, &args[1..]),
    }
}

fn run_cli(cmd: &str, args: &[String]) -> anyhow::Result<()> {
    if let Err(e) = spectra_rt::block_on(cli::run(cmd, args)) {
        eprintln!("spectra-mail: {e:#}");
        std::process::exit(1);
    }
    Ok(())
}
