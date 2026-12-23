#!/usr/bin/env bash
# Renders the Mail window's gallery pages to PNGs, off-screen, with fake
# data only (no service, no mail server), to compare with the
# mockups (docs/designs/mockups: MailWindow, MailReading, MailCompose,
# MailAccounts with the accounts kit, MailHtml).
#   tools/gallery/render.sh <outdir> [filled|outlined|flat|all] [Page,Page]
# Pages: Mail{Window,Rail,One,OneRail,OneFolders,Keys,Narrow,NarrowList,Reply,Sharing,Empty,Add,Settings,From,Labels,RowActions,RowActionsStarred,RowActionsKeys},
# Mail{LabelCreate,BoxMenu,BoxRename,BoxNew,BoxDelete,Categories,CategoryDrag,CategoryMenu} (M24),
# Compose{Group,Contacts,Spell} (completion rows as Contacts look elsewhere),
# ComposeChips{,Typing,Selected,Tip,TipStranger,Wrap,Folded,Sharing} (M22 RC1: the To field's chips),
# Mail{Contacts,ContactStranger,ContactExisting,ContactAdded,ContactNone,ContactsSharing} (M19),
# Html{Adapted,Original,Booking,BookingAdapted,News,NewsAdapted,Dark,Narrow,Digest,DigestAdapted,DigestNarrow,
# Notification,NotificationAdapted,NotificationNarrow}: the demo's HTML mail through
# the service's real pipeline (cargo writes them first, GALLERY_HTML).
# Isolated as the shell's gallery: a private
# Xvfb (-nolisten unix, tools/lib/xvfb.sh), temporary XDG dirs, no D-Bus, no
# service (SPECTRA_SOCKET points nowhere). GALLERY_ENTRY=html-probe.qml runs the
# HTML probe (the demo's HTML mail in HtmlView; pages: Html). GALLERY_ENTRY=list-probe.qml runs
# the list probe instead (input on the list; prints GALLERY OK or FAIL; a
# build sandbox without GL sets QT_QUICK_BACKEND=software).
# GALLERY_ENTRY=img-probe.qml runs the picture probe (every fixture picture keeps
# its bitmap's shape; GALLERY_OUT gets a PNG per case).
# GALLERY_ENTRY=card-probe.qml runs the contact card probe (M19; pages: Card).
# GALLERY_ENTRY=tab-probe.qml runs the Tab probe (compose and the inline
# reply; pages: Compose). GALLERY_ENTRY=chips-probe.qml runs the chips probe
# (M22: the To field's chips under real keys; pages: Chips).
# GALLERY_SCALE=2 renders at that
# device pixel ratio. Needs qs on PATH (nix develop).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
out=${1:?usage: render.sh <outdir> [style|all] [pages]}
style=${2:-filled}
pages=${3:-}
qs=${QS:-$(command -v qs || true)}
[ -n "$qs" ] || {
    echo "render.sh: qs not found (run in nix develop or set QS)" >&2
    exit 1
}
# The fonts: SPECTRA_FONT_DIR, else the dev shell's link, else the kit's
# package of this flake's pin (never the system's fallback fonts).
fonts=${SPECTRA_FONT_DIR:-}
if [ -z "$fonts" ] && ls "$repo"/shell/assets/fonts/*.ttf >/dev/null 2>&1; then
    fonts=$repo/shell/assets/fonts
fi
if [ -z "$fonts" ]; then
    fonts=$(nix build --no-link --print-out-paths --inputs-from "$repo" kit#fonts 2>/dev/null) || {
        echo "render.sh: no fonts (set SPECTRA_FONT_DIR)" >&2
        exit 1
    }
fi
# The HTML view (Spectra.Mail.Html, M15): SPECTRA_MAIL_HTML_QML, else this
# flake's package.
html_qml=${SPECTRA_MAIL_HTML_QML:-}
if [ -z "$html_qml" ]; then
    html_qml=$(nix build --no-link --print-out-paths "$repo#spectra-mail-html" 2>/dev/null)/lib/qt-6/qml || {
        echo "render.sh: no HTML view (set SPECTRA_MAIL_HTML_QML)" >&2
        exit 1
    }
fi
mkdir -p "$out"
out=$(cd "$out" && pwd)
html=${GALLERY_HTML:-}
if [ -z "$html" ] && { [ -z "$pages" ] || [[ $pages == *Html* ]]; }; then
    html=$(mktemp "${TMPDIR:-/tmp}/mail-gallery-html.XXXXXX.json")
    trap 'rm -f -- "$html"' EXIT
    MAIL_GALLERY_HTML=$html cargo test -q --manifest-path "$repo/Cargo.toml" -p spectra-mail --lib \
        content::tests::export_for_the_gallery -- --ignored >/dev/null
fi
pictures=${GALLERY_PICTURES:-}
if [ -z "$pictures" ] && [ "${GALLERY_ENTRY:-}" = img-probe.qml ]; then
    pictures=$(mktemp "${TMPDIR:-/tmp}/mail-gallery-pictures.XXXXXX.json")
    trap 'rm -f -- "$pictures"' EXIT
    MAIL_GALLERY_PICTURES=$pictures cargo test -q --manifest-path "$repo/Cargo.toml" -p spectra-mail --lib \
        content::pictures_tests::export_pictures_for_the_gallery >/dev/null
fi
[ "$style" = all ] && styles="filled outlined flat" || styles=$style
status=0
for s in $styles; do
    rt=$(mktemp -d "${TMPDIR:-/tmp}/mail-gallery.XXXXXX")
    . "$here/../lib/xvfb.sh"
    xvfb_up 1920x1200x24 "$rt/xvfb.log" || exit 1
    xpid=$XVFB_PID
    rc=0
    log=$(env -i HOME="$rt" PATH="$PATH" LANG="${LANG:-C.UTF-8}" \
        XDG_RUNTIME_DIR="$rt" XDG_CACHE_HOME="$rt/cache" XDG_STATE_HOME="$rt/state" \
        DISPLAY="$XVFB_DISPLAY" QT_QPA_PLATFORM=xcb LIBGL_ALWAYS_SOFTWARE=1 \
        SPECTRA_SOCKET="$rt/no-service.sock" SPECTRA_FONT_DIR="$fonts" \
        GALLERY_OUT="$out" GALLERY_STYLE="$s" GALLERY_PAGES="$pages" GALLERY_TMP="$rt" \
        GALLERY_DATA="${GALLERY_DATA:-}" \
        GALLERY_HTML="$html" \
        GALLERY_PICTURES="$pictures" \
        QML_IMPORT_PATH="$html_qml" \
        ${GALLERY_SCALE:+QT_SCALE_FACTOR=$GALLERY_SCALE} \
        ${QT_QUICK_BACKEND:+QT_QUICK_BACKEND=$QT_QUICK_BACKEND} \
        ${FONTCONFIG_FILE:+FONTCONFIG_FILE=$FONTCONFIG_FILE} \
        timeout "${GALLERY_TIMEOUT:-60}" "$qs" -p "$here/${GALLERY_ENTRY:-shell.qml}" 2>&1) || rc=$?
    [ "$rc" = 0 ] || status=$rc
    kill "$xpid" 2>/dev/null || true
    wait "$xpid" 2>/dev/null || true
    case $rt in */mail-gallery.??????) rm -rf -- "$rt" ;; esac
    grep -E 'GALLERY (WROTE|FAIL|OK)' <<<"$log" | sed 's/.*GALLERY/GALLERY/' || true
    problems=$(grep -E "GALLERY FAIL|ERROR|WARN|TypeError|ReferenceError" <<<"$log" |
        grep -vE "HYPRLAND_INSTANCE_SIGNATURE|DBus|wl_display|global_shortcuts|GlobalShortcut|Socket error|no-service.sock" || true)
    if [ -n "$problems" ]; then
        echo "$problems" >&2
        status=1
    fi
done
exit "$status"
