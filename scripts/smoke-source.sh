#!/usr/bin/env bash
# Run with prepopulated Cargo and Gradle caches. Linux unshare needs user namespaces.
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/env.sh
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$PWD/.tools/sdk/android-ndk-r27c}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/source-smoke}"
export CARGO_NET_OFFLINE=true
python3 scripts/source.py --check
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
unzip -qq "${RHK_HANDOFF_DIR:-$PWD}/RED-HARD-KISS-LOCKER-SOURCE.zip" -d "$tmp"
cd "$tmp/RED-HARD-KISS-LOCKER"
test -x android/gradlew && test -x scripts/android-native.sh
# Prove the check rejects the exact omission in the original handoff and
# rejects a substituted wrapper. Mutate only the fresh temporary extraction.
jar=android/gradle/wrapper/gradle-wrapper.jar
mv "$jar" "$tmp/wrapper"
if python3 scripts/source.py --id >/dev/null 2>&1; then exit 1; fi
printf 'invalid wrapper' > "$jar"
if python3 scripts/source.py --id >/dev/null 2>&1; then exit 1; fi
mv "$tmp/wrapper" "$jar"
echo "PASS missing and substituted wrappers rejected"
python3 scripts/source.py --id
unshare --user --map-root-user --net bash -eu -c '
ip link set lo up
test "$(ls /sys/class/net)" = lo || test "$(ip -o link show | wc -l)" = 1
echo "Only loopback is available"
(cd android && ./gradlew --offline --version)
cargo metadata --locked --offline --no-deps --format-version 1 >/dev/null
cargo test --offline --locked --release -p locker --lib
scripts/build-android.sh
'
