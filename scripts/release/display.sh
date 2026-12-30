#!/usr/bin/env bash
# Exercise the packaged bytes in the existing test harness without replacing developer binaries.
set -euo pipefail
a="${RHK_RELEASE_WORK:-$PWD/.tools/public-alpha}"
trial=$(mktemp -d "$a/verify/display.XXXXXX")
mkdir -p "$trial"/{.tools,target,scripts}
cp Cargo.toml "$trial/"
cp scripts/{env.sh,test-ui.sh,ui-test.py,test-glass.sh,glass-terminal.py,glass-test.py,test-warning.py} "$trial/scripts/"
for t in display kwin ubuntu bin cargo rustup; do
    if [[ -d .tools/$t ]]; then ln -s "$PWD/.tools/$t" "$trial/.tools/$t"; fi
done
ln -s "$(cat "$a/last-lab")/RED-HARD-KISS-LOCKER" "$trial/target/release"
echo "$trial" >"$a/display-trial"
rc=0
for mode in "$@"; do
    case "$mode" in plain|glass|warning) test=test-ui.sh;; *) test=test-glass.sh;; esac
    if "$trial/scripts/$test" "$mode" >"$a/ui-$mode.log" 2>&1; then
        echo "PASS $mode"
    else
        tail -10 "$a/ui-$mode.log"
        rc=1
    fi
done
exit "$rc"
