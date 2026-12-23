{
    config,
    inputs,
    ...
}: {
    # The modules on stand-ins (nix/tests/modules.nix): Mail alone brings Contacts (M21).
    perSystem = {
        self',
        lib,
        pkgs,
        ...
    }: let
        # Contacts from another path, so only its module's key makes it one.
        copy = builtins.path {
            path = inputs.contacts;
            name = "contacts-copy";
        };
        failed = import ../tests/modules.nix {
            inherit pkgs;
            home = config.flake.homeManagerModules.default;
            nixos = config.flake.nixosModules.default;
            contactsHome = "${copy}/nix/home";
            contactsNixos = "${copy}/nix/nixos";
        };
    in {
        checks.settings = import ../tests/settings.nix {
            inherit pkgs;
            home = config.flake.homeManagerModules.default;
            mail = self'.packages.spectra-mail;
        };
        checks.modules =
            if failed == []
            then pkgs.runCommand "modules-check" {} "touch $out"
            else throw "modules check: ${lib.concatStringsSep "; " failed}";
    };
}
