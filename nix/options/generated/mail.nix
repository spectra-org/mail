# Written by hand in the generator's shape until the shell's generator
# (spectra-org/shell/tools/nix-options/gen) knows mail; then generated from
# spectra-mail-core's config types like every app's.
{ lib, o }:
let
  t = lib.types;
  d.Server = t.submodule { options = {
    host = o.opt { type = t.str; description = "The server's host."; rust = ""; };
    port = o.opt { type = t.port; description = "The server's port."; rust = 0; };
    security = o.opt { type = t.enum [ "tls" "starttls" "none" ]; description = "`tls` (993/465), `starttls` (143/587, Bridge) or `none` (only to 127.0.0.1)."; rust = "tls"; };
  }; };
in
{
  accounts = o.opt { type = (t.listOf (t.attrsOf t.anything)); description = "Accounts the config declares (optional, locked in the app): `name`, `kind` (`imap`, `proton`),\n`address`, `imap`/`smtp` (host, port, security), `username`, `password_file`, `password_command`,\n`tls_cert`, `colour`, `aliases`, `signature`, `notify`. Never a password."; rust = [ ]; };
  compose = o.opt { type = t.submodule { options = {
    group_bcc = o.opt { type = t.bool; description = "A group of Contacts goes to Bcc wherever it is typed (its members\ndon't see each other); false: where it is typed. Each mail can\nchange it in the group's menu."; rust = true; };
    spellcheck = o.opt { type = (t.listOf t.str); description = "The spellcheck languages of every draft (`en_GB`), or a list\n(`[\"de_DE\", \"en_US\"]`), all checked at once: a word is fine when any\nof them accepts it. Empty: the system's.\nOne for all accounts."; rust = [ ]; };
  }; }; description = "`[compose]`: writing mail."; rust = { group_bcc = true; spellcheck = [ ]; }; };
  discover = o.opt { type = t.submodule { options = {
    ispdb = o.opt { type = t.bool; description = "Ask Thunderbird's database (autoconfig.thunderbird.net) about the address's domain (only the domain is sent)."; rust = true; };
  }; }; description = "`[discover]`: how Add account finds a provider's settings."; rust = { ispdb = true; }; };
  enable = o.opt { type = t.bool; description = "Use the mail app (on where it is installed unless set)."; rust = true; };
  html = o.opt { type = t.submodule { options = {
    designed = o.opt { type = t.enum [ "adapted" "card" ]; description = "A mail with backgrounds of its own (a newsletter): `adapted` to the theme, or shown as designed on its paper (`card`). `O` on a mail shows the other, remembered per sender."; rust = "adapted"; };
    dim_images = o.opt { type = t.bool; description = "In a dark theme, dim images a little."; rust = false; };
    look = o.opt { type = t.enum [ "adapted" "original" ]; description = "`adapted`: themed like the shell; `original`: as sent. `O` on a mail shows the other look, remembered per sender."; rust = "adapted"; };
  }; }; description = "`[html]`: HTML mail (M9)."; rust = { designed = "adapted"; dim_images = false; look = "adapted"; }; };
  keys = o.opt { type = (t.attrsOf t.str); description = "Keys by action (`archive = \"e\"`): the window's defaults where unset."; rust = { }; };
  labels = o.opt { type = t.submodule { options = {
    colours = o.opt { type = (t.attrsOf t.str); description = "A label's name to a theme colour role (`Receipts = \"peach\"`); the others keep Mail's own colour for their name."; rust = { }; };
  }; }; description = "`[labels]`: how labels look (Bridge carries no colours)."; rust = { colours = { }; }; };
  notifications = o.opt { type = t.submodule { options = {
    enable = o.opt { type = t.bool; description = "A notification per new mail, with its sender and subject."; rust = true; };
    mailboxes = o.opt { type = (t.listOf t.str); description = "Which mailboxes notify, by role (`inbox`) or name."; rust = [ "inbox" ]; };
  }; }; description = "`[notifications]`."; rust = { enable = true; mailboxes = [ "inbox" ]; }; };
  proton = o.opt { type = t.submodule { options = {
    bridge = o.opt { type = t.enum [ "find" "run" ]; description = "`find`: use a Bridge that runs, never start one; `run`: start `protonmail-bridge --grpc --no-window` when none runs (Mail signs in through it, M12)."; rust = "run"; };
    categories = o.opt { type = t.submodule { options = {
      counts = o.opt { type = t.bool; description = "Unread counts on the tabs; off: a dot for mail new since you last looked (Proton's defaults)."; rust = false; };
      enable = o.opt { type = t.bool; description = "Off: Mail starts its Bridge without them and shows no tabs."; rust = true; };
      notify = o.opt { type = (t.listOf (t.enum [ "primary" "social" "promotions" "newsletters" "transactions" "updates" ])); description = "Which categories notify new Inbox mail (Proton's default: Primary; Forums counts as Primary)."; rust = [ "primary" ]; };
      show = o.opt { type = (t.listOf (t.enum [ "primary" "social" "promotions" "newsletters" "transactions" "updates" ])); description = "The tabs, in Proton's order whatever the order here; Primary always. A hidden category's mail shows under Primary, as in Proton."; rust = [ "primary" "social" "promotions" "newsletters" ]; };
    }; }; description = "`[proton.categories]`: Proton's categories (M24). Mail's Bridge serves them; the tabs show by themselves over a Proton Inbox and the unified Inbox once Bridge does. The defaults are Proton's own."; rust = { counts = false; enable = true; notify = [ "primary" ]; show = [ "primary" "social" "promotions" "newsletters" ]; }; };
    cert = o.opt { type = t.str; description = "Bridge's exported certificate (PEM), the only one trusted for it; empty: Bridge's own file."; rust = ""; };
    command = o.opt { type = t.str; description = "The Bridge command for `bridge = \"run\"`."; rust = "protonmail-bridge"; };
    imap_port = o.opt { type = t.port; description = "Bridge's IMAP port on 127.0.0.1."; rust = 1143; };
    smtp_port = o.opt { type = t.port; description = "Bridge's SMTP port on 127.0.0.1."; rust = 1025; };
    settings = o.opt { type = t.str; description = "Bridge's settings folder (its control file `grpcServerConfig.json`); empty: `~/.config/protonmail/bridge-v3`."; rust = ""; };
  }; }; description = "`[proton]`: Proton Mail through Proton Mail Bridge (M3)."; rust = { bridge = "run"; categories = { counts = false; enable = true; notify = [ "primary" ]; show = [ "primary" "social" "promotions" "newsletters" ]; }; cert = ""; command = "protonmail-bridge"; imap_port = 1143; settings = ""; smtp_port = 1025; }; };
  sync = o.opt { type = t.submodule { options = {
    bodies_days = o.opt { type = (t.ints.between 1 3650); description = "Bodies of mail from the last this many days are fetched and kept (search finds their text)."; rust = 90; };
    poll_minutes = o.opt { type = (t.ints.between 1 1440); description = "Mailboxes other than the inbox are looked at this often (minutes)."; rust = 5; };
  }; }; description = "`[sync]`: how the service keeps the local cache."; rust = { bodies_days = 90; poll_minutes = 5; }; };
  views = o.opt { type = (t.listOf (t.submodule { options = {
    name = o.opt { type = t.str; description = "The view's name."; rust = ""; };
    query = o.opt { type = t.str; description = "Its search query."; rust = ""; };
  }; })); description = "Your own smart views under the unified ones."; rust = [ ]; };
  window = o.opt { type = t.submodule { options = {
    decorations = o.opt { type = t.enum [ "auto" "app" "system" "none" ]; description = "The title bar and buttons of the Mail and compose windows."; rust = "auto"; };
    rail_below = o.opt { type = (t.ints.between 400 4000); description = "Below this window width (px) the sidebar starts as the rail."; rust = 1100; };
    sidebar = o.opt { type = t.enum [ "open" "rail" ]; description = "How the sidebar starts the first time; after that the window keeps what you left it at (`b`)."; rust = "open"; };
  }; }; description = "`[window]`: the Mail window."; rust = { decorations = "auto"; rail_below = 1100; sidebar = "open"; }; };
}
