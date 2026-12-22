pkgs:
with pkgs; [
    dbus # the tests' private bus (dbus-daemon), tools/sandbox
    xvfb # the gallery (tools/gallery/render.sh)
    socat
    coreutils
]
