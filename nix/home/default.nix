# programs.spectra.mail with Contacts (M21), the revision this repo's flake.lock pins;
# the flake's homeManagerModules take Contacts from its input instead.
{
    imports = [./mail.nix ((import ../sources.nix).contacts + "/nix/home")];
}
