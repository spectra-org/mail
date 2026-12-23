# programs.spectra.mail with Contacts on NixOS, the revision this repo's flake.lock
# pins; the flake's nixosModules take Contacts from its input instead.
{
    imports = [./mail.nix ((import ../sources.nix).contacts + "/nix/nixos")];
}
