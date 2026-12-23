# Proton Mail Bridge with Proton's categories over IMAP (M24 CS2): off unless
# PROTON_BRIDGE_CATEGORIES=1; the upstream text is UPSTREAM.md.
{protonmail-bridge}:
protonmail-bridge.overrideAttrs (old: {
    patches = (old.patches or []) ++ [./categories.patch];
    # The package's own tests build only cmd/; the patched package's run here, with and without the variable.
    doCheck = true;
    postCheck =
        (old.postCheck or "")
        + ''
            go test ./internal/services/imapservice/
            PROTON_BRIDGE_CATEGORIES=1 go test ./internal/services/imapservice/
        '';
})
