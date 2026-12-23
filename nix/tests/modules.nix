# The home-manager and NixOS modules evaluated on stand-ins for the options they
# set (no home-manager or nixpkgs.lib.nixosSystem here): Mail alone brings
# Contacts, wired together (M21). A list of failure messages, empty when good.
{
    pkgs,
    home,
    nixos,
    # Contacts' own modules, imported once more beside Mail's.
    contactsHome,
    contactsNixos,
}: let
    inherit (pkgs) lib;
    t = lib.types;
    # Attribute sets merged key by key, lists concatenated (as systemd unit options).
    merged = lib.mkOptionType {
        name = "merged";
        merge = loc: defs: let
            vs = map (d: d.value) defs;
        in
            if lib.all lib.isAttrs vs
            then (t.attrsOf merged).merge loc defs
            else if lib.all lib.isList vs
            then lib.concatLists vs
            else t.anything.merge loc defs;
    };
    opt = default:
        lib.mkOption {
            type = merged;
            inherit default;
        };
    list = lib.mkOption {
        type = t.listOf t.anything;
        default = [];
    };
    hmStubs = {
        options = {
            home.packages = list;
            home.sessionVariables = opt {};
            xdg.configFile = opt {};
            xdg.mimeApps.defaultApplications = opt {};
            systemd.user.services = opt {};
            systemd.user.sessionVariables = opt {};
            warnings = list;
        };
    };
    nixosStubs = {
        options = {
            environment.systemPackages = list;
            environment.sessionVariables = opt {};
            systemd.package = lib.mkOption {default = pkgs.systemd;};
            systemd.user.services = opt {};
            xdg.mime.defaultApplications = opt {};
        };
    };
    marker = n: pkgs.writeShellScriptBin n "";
    mailPkg = marker "spectra-mail";
    contactsPkg = marker "spectra-contacts";
    eval = stubs: modules: set:
        (lib.evalModules {
            modules =
                [stubs]
                ++ modules
                ++ [
                    {_module.args.pkgs = pkgs;}
                    {
                        programs.spectra =
                            lib.recursiveUpdate {
                                mail.package = mailPkg;
                                contacts.package = contactsPkg;
                            }
                            set;
                    }
                ];
        }).config;
    hm = eval hmStubs [home];
    os = eval nixosStubs [nixos];
    bin = "${contactsPkg}/bin/spectra-contacts";
    has = x: l: lib.elem x l;
    check = name: ok: lib.optional (!ok) name;

    a = hm {mail.enable = true;};
    off = hm {
        mail.enable = true;
        mail.contacts.enable = false;
    };
    alone = hm {contacts.enable = true;};
    # A dotfile that imports Contacts' module too: still one Contacts.
    both = eval hmStubs [home contactsHome] {mail.enable = true;};
    nBoth = eval nixosStubs [nixos contactsNixos] {mail.enable = true;};
    bridge = hm {
        mail.enable = true;
        mail.proton.runBridge = true;
        mail.proton.bridgePackage = marker "protonmail-bridge";
    };
    noCats = hm {
        mail.enable = true;
        mail.proton.runBridge = true;
        mail.proton.bridgePackage = marker "protonmail-bridge";
        mail.settings.proton.categories.enable = false;
    };
    noAuto = hm {
        mail.enable = true;
        mail.autostart = false;
    };
    # The login gate: waits for the unlock, then starts `units` (and nothing else at login).
    gate = svc: units: let
        g = svc.spectra-mail-autostart;
        exec = g.Service.ExecStart or g.serviceConfig.ExecStart;
    in
        lib.elemAt exec 0
        == "${mailPkg}/bin/spectra-mail wait-keyring"
        && lib.hasSuffix "start --no-block ${lib.concatStringsSep " " units}" (lib.elemAt exec 1)
        && (g.Service.TimeoutStartSec or g.serviceConfig.TimeoutStartSec) == "infinity";
    loginless = svc: lib.all (u: !(svc ? ${u}) || !(svc.${u} ? Install) && !(svc.${u} ? wantedBy)) ["spectra-mail" "spectra-contacts" "spectra-mail-bridge"];
    n = os {mail.enable = true;};
    nOff = os {
        mail.enable = true;
        mail.contacts.enable = false;
        mail.defaultMailClient = false;
    };
in
    check "hm: mail alone installs both packages" (has mailPkg a.home.packages && has contactsPkg a.home.packages)
    ++ check "hm: both units" (a.systemd.user.services ? spectra-mail && a.systemd.user.services ? spectra-contacts)
    ++ check "hm: mail's unit names Contacts' binary" (has "SPECTRA_CONTACTS=${bin}" a.systemd.user.services.spectra-mail.Service.Environment)
    ++ check "hm: the session names it too" (a.home.sessionVariables.SPECTRA_CONTACTS == bin)
    ++ check "hm: at login only the gate, which starts Mail and Contacts after the unlock" (loginless a.systemd.user.services && a.systemd.user.services.spectra-mail-autostart.Install.WantedBy == ["graphical-session.target"] && gate a.systemd.user.services ["spectra-mail.service" "spectra-contacts.service"])
    ++ check "hm: Bridge only after the unlock" (loginless bridge.systemd.user.services && bridge.systemd.user.services ? spectra-mail-bridge && gate bridge.systemd.user.services ["spectra-mail.service" "spectra-contacts.service" "spectra-mail-bridge.service"])
    ++ check "hm: Bridge serves Proton's categories by default" (bridge.systemd.user.services.spectra-mail-bridge.Service.Environment == ["PROTON_BRIDGE_CATEGORIES=1"])
    ++ check "hm: proton.categories.enable = false, Bridge without them" (noCats.systemd.user.services.spectra-mail-bridge.Service.Environment == [])
    ++ check "hm: autostart = false, no gate" (!(noAuto.systemd.user.services ? spectra-mail-autostart) && loginless noAuto.systemd.user.services)
    ++ check "hm: Mail is the mailto: handler" (a.xdg.mimeApps.defaultApplications."x-scheme-handler/mailto" == ["spectra-mail.desktop"])
    ++ check "hm: Contacts' module beside Mail's" (lib.count (p: p == contactsPkg) both.home.packages == 1)
    ++ check "nixos: Contacts' module beside Mail's" (lib.count (p: p == contactsPkg) nBoth.environment.systemPackages == 1)
    ++ check "hm: contacts.enable = false leaves Contacts out" (!(has contactsPkg off.home.packages) && !(off.systemd.user.services ? spectra-contacts) && !(off.home.sessionVariables ? SPECTRA_CONTACTS))
    ++ check "hm: Contacts alone, no Mail" (has contactsPkg alone.home.packages && !(has mailPkg alone.home.packages) && !(alone.systemd.user.services.spectra-contacts ? Install))
    ++ check "nixos: mail alone installs both packages" (has mailPkg n.environment.systemPackages && has contactsPkg n.environment.systemPackages)
    ++ check "nixos: both units, started by the gate after the unlock" (n.systemd.user.services ? spectra-contacts && loginless n.systemd.user.services && n.systemd.user.services.spectra-mail-autostart.wantedBy == ["graphical-session.target"] && gate n.systemd.user.services ["spectra-mail.service" "spectra-contacts.service"])
    ++ check "nixos: mail's unit names Contacts' binary" (n.systemd.user.services.spectra-mail.environment.SPECTRA_CONTACTS == bin)
    ++ check "nixos: Mail is the mailto: handler" (n.xdg.mime.defaultApplications."x-scheme-handler/mailto" == "spectra-mail.desktop")
    ++ check "nixos: contacts.enable = false leaves Contacts out" (!(has contactsPkg nOff.environment.systemPackages) && !(nOff.systemd.user.services ? spectra-contacts) && gate nOff.systemd.user.services ["spectra-mail.service"] && nOff.xdg.mime.defaultApplications == {})
