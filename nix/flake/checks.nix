{
    inputs,
    self,
    ...
}: {
    # clippy and the tests in the sandbox, every package builds (`nix flake
    # check` alone only evaluates them), and the kit's tree checks on this repo
    # (qmldir, scroll views, sizes, imports, cross-repo pins; tools/arch-allow.txt).
    # This repo's own checks: the other files here.
    perSystem = {
        config,
        inputs',
        lib,
        pkgs,
        ...
    }: let
        lint =
            if inputs ? kit
            then inputs'.kit.packages.spectra-lint
            else config.packages.spectra-lint;
    in {
        checks =
            {
                workspace-clippy = config.packages.spectra-workspace.clippy;
                # The notification tests run against a fake server on a dbus-daemon of their own.
                workspace-tests = config.packages.spectra-workspace.tests.overrideAttrs (o: {
                    nativeBuildInputs = (o.nativeBuildInputs or []) ++ [pkgs.dbus];
                });
                # Plasma 6 with KWallet as the keyring: Mail and Contacts as plain
                # apps on KWin, the secret in the wallet, Mail asking Contacts (needs KVM).
                vm-kde = import ../vm/kde.nix {
                    inherit pkgs;
                    inherit (config.packages) spectra-workspace;
                    nixosModule = self.nixosModules.default;
                };
                # A login whose GNOME Keyring is unlocked only later (autologin, the lock
                # screen): nothing starts or asks before the unlock, then Mail and Contacts do.
                vm-keyring-locked = import ../vm/keyring-locked.nix {
                    inherit pkgs;
                    inherit (config.packages) spectra-workspace;
                    nixosModule = self.nixosModules.default;
                };
                lint = pkgs.runCommand "spectra-lint-check" {} ''
                    ${lint}/bin/spectra-lint ${../..}
                    touch $out
                '';
            }
            // lib.mapAttrs' (n: lib.nameValuePair "package-${n}") config.packages;
    };
}
