#!/usr/bin/env bash
# A backup restored as a user would (ADR-036), through the restart the self-tests leave out.
# Usage: tools/restore-restart.sh <display>. Build first: cargo build -p sealwax-uitest.
# The self-test restore-backup makes a backup of a fictional profile, empties the profile, restores
# the backup into it and quits; this time the same process then becomes a new Sealwax (exec), as
# the released one does, which must move the profile into place, open it and end by itself after
# some seconds. Both go by the same name on the bus, so the new one waits for the old one to let
# go of it. tests/restore/check.sealwax-test looks at what the user has then.
# Run by tools/ci.sh --ui.
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."

display=${1:?usage: tools/restore-restart.sh <display>}
selftest=$(cargo metadata --format-version 1 --no-deps |
    python3 -I -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')/debug/sealwax-selftest
base=$PWD/.local/restore-restart
rm -rf -- "$base"
root=$base/root
# A debug build's own folders have another name than the self-test's.
for kind in config data state cache; do
    mkdir -p "$root/$kind/sealwax"
    ln -s sealwax "$root/$kind/sealwax-devel"
done

fail() {
    echo "restore-restart: $1; see $base" >&2
    exit 1
}

SEALWAX_SELFTEST_ROOT=$root SEALWAX_HEADLESS_TIMEOUT=120 tools/headless.sh "$display" \
    env SEALWAX_APP_ID=io.github.pixdevsapps.Sealwax.Devel SEALWAX_SELFTEST_RESTART=1 \
    SEALWAX_EXIT_AFTER_MS=4000 \
    XDG_CONFIG_HOME="$root/config" XDG_DATA_HOME="$root/data" \
    XDG_STATE_HOME="$root/state" XDG_CACHE_HOME="$root/cache" \
    "$selftest" --self-test tests/selftest/restore-backup.sealwax-test \
    >"$base/restore.log" 2>&1 || fail "the restore or the start after it failed"
grep -q 'starting again' "$base/restore.log" || fail "Sealwax didn't start again"
sed '1,/starting again/d' "$base/restore.log" >"$base/second.log"
grep -q 'a restored profile was put in place' "$base/second.log" || fail "nothing was put in place"
grep -q 'first-frame' "$base/second.log" || fail "no window opened after the restart"

[[ -e $root/data/sealwax/restore ]] && fail "the private folder is still there"
[[ -e $root/config/sealwax/config.toml.before-restore ]] || fail "the old config.toml wasn't kept"
grep -q '^# \[\[open_with\]\]' "$root/config/sealwax/config.toml" || fail "the command isn't off"

SEALWAX_SELFTEST_ROOT=$root SEALWAX_HEADLESS_TIMEOUT=120 \
    tools/headless.sh "$display" "$selftest" \
    --self-test tests/restore/check.sealwax-test >"$base/check.log" 2>&1 || {
    grep -A3 '^not ok' "$base/check.log" >&2 || true
    fail "the restored profile isn't right"
}
echo "restore and restart: $(grep '^# .* steps passed' "$base/restore.log"), then $(grep '^# .* steps passed' "$base/check.log")"
