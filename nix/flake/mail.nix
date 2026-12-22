{
    # The mail app: service, CLI and the Mail window; its home-manager module
    # (with or without the shell's); the window probe and the budget probe in qs.
    flake.lib.docs.fragments.mail = ../../docs;
    flake.homeManagerModules = rec {
        default = {imports = [../home];};
        spectra-mail = default;
    };
    perSystem = {
        config,
        inputs',
        pkgs,
        ...
    }: let
        kit = inputs'.kit.packages.spectra-qml-kit;
    in {
        packages.spectra-mail = pkgs.callPackage ../package.nix {
            inherit (config.packages) spectra-workspace;
            spectra-qml-kit = kit;
        };
    };
}
