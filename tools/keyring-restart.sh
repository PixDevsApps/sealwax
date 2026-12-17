#!/usr/bin/env bash
# The keyring's daemon restarted under a running Sealwax: engine/tests/keyring_restart.rs against
# the real gnome-keyring-daemon and a stand-in that opens a prompt, one test after the other, on a
# private bus that can't start any service, with a home, a runtime folder and a keyring of its own.
# Nothing of the user's session or keyring is reached.
# Usage: tools/keyring-restart.sh. Run by tools/ci.sh --ui.
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."

command -v gnome-keyring-daemon >/dev/null || {
    echo "keyring-restart: gnome-keyring isn't installed" >&2
    exit 1
}
cargo test -q -p sealwax-engine --test keyring_restart --no-run
binary=$(cargo test -p sealwax-engine --test keyring_restart --no-run --message-format=json 2>/dev/null |
    sed -n 's/.*"executable":"\([^"]*keyring_restart[^"]*\)".*/\1/p' | tail -n 1)
[[ -x $binary ]] || {
    echo "keyring-restart: the test wasn't built" >&2
    exit 1
}

base=$PWD/.local/keyring-restart
rm -rf -- "$base"
mkdir -p -m 700 "$base/home" "$base/run" "$base/data"
log=$base/test.log
if ! env -i PATH="$PATH" LC_ALL=C.UTF-8 HOME="$base/home" XDG_RUNTIME_DIR="$base/run" \
    XDG_DATA_HOME="$base/data" XDG_CONFIG_HOME="$base/home/config" \
    XDG_CACHE_HOME="$base/home/cache" XDG_STATE_HOME="$base/home/state" \
    SEALWAX_KEYRING_TEST="$base" RUST_BACKTRACE=1 \
    dbus-run-session --config-file="$PWD/tools/headless-dbus.conf" -- \
    timeout --kill-after=5 300 "$binary" --ignored --nocapture --test-threads=1 >"$log" 2>&1; then
    cat "$log" >&2
    echo "keyring-restart: failed; see $log" >&2
    exit 1
fi
echo "keyring restart: $(grep '^test result' "$log")"
