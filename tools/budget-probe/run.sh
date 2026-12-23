#!/usr/bin/env bash
# The budget (decision M7): the Mail window open in under 1 s (from the
# command to the first list, from the cache) and Mail (service + window)
# under 150 MB of its own memory with two accounts. Two fake servers on
# 127.0.0.1 (an IMAP account and a fake Bridge, a few thousand made-up
# mails each), the service synced first, then the window started and
# timed; the anonymous memory (RssAnon) of both read from /proc. Fails
# above the budget.
#   tools/budget-probe/run.sh            (inside tools/sandbox; the flake check runs it isolated by hand)
# Env: BUDGET_MS (1000), BUDGET_MB (150), PROBE_MAILS (2000 per account),
# SPECTRA_MAIL / SPECTRA_MAIL_FAKE / QS (binaries; else PATH), SPECTRA_MAIL_HTML_QML
# (the HTML view's QML import path, M15).
# Never touches a real server, keyring or session: password files, a
# private runtime dir, DBUS_SESSION_BUS_ADDRESS=disabled:, a private Xvfb.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
budget_ms=${BUDGET_MS:-1000}
budget_mb=${BUDGET_MB:-150}
mails=${PROBE_MAILS:-2000}
mail=${SPECTRA_MAIL:-$(command -v spectra-mail || true)}
fake=${SPECTRA_MAIL_FAKE:-$(command -v spectra-mail-fake || true)}
qs=${QS:-$(command -v qs || true)}
shell=${SPECTRA_MAIL_SHELL_DIR:-$repo/shell}
for b in "$mail" "$fake" "$qs"; do
    [ -n "$b" ] && [ -x "$b" ] || {
        echo "budget-probe: needs spectra-mail, spectra-mail-fake and qs (PATH or SPECTRA_MAIL, SPECTRA_MAIL_FAKE, QS)" >&2
        exit 2
    }
done
rt=$(mktemp -d "${TMPDIR:-/tmp}/mail-probe.XXXXXX")
pids=()
cleanup() {
    for p in "${pids[@]}"; do kill "$p" 2>/dev/null || true; done
    for p in "${pids[@]}"; do wait "$p" 2>/dev/null || true; done
    case $rt in */mail-probe.??????) rm -rf -- "$rt" ;; esac
}
trap cleanup EXIT INT TERM
export HOME=$rt XDG_RUNTIME_DIR=$rt/run XDG_STATE_HOME=$rt/state XDG_CONFIG_HOME=$rt/config XDG_CACHE_HOME=$rt/cache
export DBUS_SESSION_BUS_ADDRESS=disabled: SPECTRA_SERVICES=spawn
unset WAYLAND_DISPLAY HYPRLAND_INSTANCE_SIGNATURE DISPLAY SPECTRA_SOCKET
mkdir -p "$XDG_RUNTIME_DIR" "$XDG_STATE_HOME" "$XDG_CONFIG_HOME"
chmod 700 "$XDG_RUNTIME_DIR"

# Two fakes; their ports from their first line.
fake_up() { # name args...
    local name=$1
    shift
    "$fake" "$@" >"$rt/$name.out" 2>"$rt/$name.err" &
    pids+=($!)
    for _ in $(seq 100); do
        grep -q '^FAKE' "$rt/$name.out" 2>/dev/null && break
        sleep 0.1
    done
    grep '^FAKE' "$rt/$name.out" || {
        echo "budget-probe: the fake $name did not start" >&2
        cat "$rt/$name.err" >&2
        exit 1
    }
}
w=$(fake_up work --security tls --user me@work.example --password work-pass --seed "$mails" --cert-out "$rt/work.pem")
p=$(fake_up bridge --security starttls --bridge --user me@proton.example --password bridge-pass --seed "$mails" --cert-out "$rt/bridge.pem")
port() { sed -E "s/.*$1=([0-9]+).*/\1/" <<<"$2"; }
printf work-pass >"$rt/work.pw"
printf bridge-pass >"$rt/bridge.pw"
cat >"$rt/mail.toml" <<TOML
[sync]
bodies_days = 90

[notifications]
enable = false

[proton]
imap_port = $(port imap "$p")
smtp_port = $(port smtp "$p")
cert = "$rt/bridge.pem"

[[accounts]]
name = "work"
address = "me@work.example"
password_file = "$rt/work.pw"
tls_cert = "$rt/work.pem"
imap = { host = "127.0.0.1", port = $(port imap "$w"), security = "tls" }
smtp = { host = "127.0.0.1", port = $(port smtp "$w"), security = "tls" }

[[accounts]]
name = "proton"
kind = "proton"
address = "me@proton.example"
password_file = "$rt/bridge.pw"
TOML
export SPECTRA_MAIL_CONFIG=$rt/mail.toml SPECTRA_MAIL=$mail

"$mail" serve >"$rt/service.log" 2>&1 &
svc=$!
pids+=($svc)
# Synced: both online (the cache filled).
for i in $(seq 600); do
    s=$("$mail" status --json 2>/dev/null || true)
    [ "$(grep -o '"status":"online"' <<<"$s" | wc -l)" = 2 ] && break
    [ "$i" = 600 ] && {
        echo "budget-probe: the accounts did not sync" >&2
        cat "$rt/service.log" >&2
        exit 1
    }
    sleep 0.1
done
echo "budget-probe: synced two accounts ($mails mails each)"

. "$repo/tools/lib/xvfb.sh"
xvfb_up 1920x1200x24 "$rt/xvfb.log" || {
    cat "$rt/xvfb.log" >&2
    exit 1
}
pids+=($XVFB_PID)
[ -z "${SPECTRA_MAIL_HTML_QML:-}" ] || export QML_IMPORT_PATH=$SPECTRA_MAIL_HTML_QML
start=$(date +%s%N)
DISPLAY=$XVFB_DISPLAY QT_QPA_PLATFORM=xcb LIBGL_ALWAYS_SOFTWARE=1 SPECTRA_MAIL_PROBE=1 \
    "$qs" -p "$shell/mail-app.qml" >"$rt/window.log" 2>&1 &
win=$!
pids+=($win)
listed=""
for _ in $(seq 300); do
    if grep -q 'MAIL PROBE listed' "$rt/window.log"; then
        listed=$(date +%s%N)
        break
    fi
    sleep 0.01
done
[ -n "$listed" ] || {
    echo "budget-probe: the window drew no list" >&2
    cat "$rt/window.log" >&2
    exit 1
}
ms=$(((listed - start) / 1000000))
sleep 1
rss() { awk -v k="${2:-VmRSS}:" '$1 == k {print $2}' "/proc/$1/status"; }
# What Mail itself allocates (anonymous memory): the Qt, Mesa and
# Quickshell libraries every Quickshell window maps are shared with the
# shell's own qs, so the plain RSS (printed too) counts them once more.
mb=$((($(rss "$svc" RssAnon) + $(rss "$win" RssAnon)) / 1024))
echo "budget-probe: window open in $ms ms (budget $budget_ms); service + window $mb MB own memory (budget $budget_mb; service $(($(rss "$svc" RssAnon) / 1024)), window $(($(rss "$win" RssAnon) / 1024)); RSS with the shared libraries $((($(rss "$svc") + $(rss "$win")) / 1024)) MB)"
fail=0
[ "$ms" -le "$budget_ms" ] || {
    echo "budget-probe: FAIL: the window took $ms ms" >&2
    fail=1
}
[ "$mb" -le "$budget_mb" ] || {
    echo "budget-probe: FAIL: $mb MB" >&2
    fail=1
}
exit $fail
