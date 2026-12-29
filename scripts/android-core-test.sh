#!/usr/bin/env bash
# Only execute in a disposable, explicitly selected emulator. No device enrollment.
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/env.sh
serial=${RHK_TEST_EMULATOR:?Supply a disposable emulator serial}
[[ "$serial" =~ ^emulator-[0-9]+$ ]] || exit 2
ndk=${ANDROID_NDK_HOME:-$PWD/.tools/sdk/android-ndk-r27c}
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin/x86_64-linux-android30-clang"
export CARGO_TARGET_X86_64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
exe=$(cargo test --release --offline --locked -p locker-android --target x86_64-linux-android --no-run --message-format json | python3 -c 'import json,sys
for message in map(json.loads,sys.stdin):
    if message.get("executable") and message["profile"]["test"]:print(message["executable"])')
test -x "$exe"
if [ "${1:-}" = --build-only ]; then echo "$exe"; exit 0; fi
device() { "$ANDROID_HOME/platform-tools/adb" -P "${ANDROID_ADB_SERVER_PORT:-5037}" -s "$serial" "$@"; }
[ "$(device shell getprop ro.kernel.qemu | tr -d '\r')" = 1 ] || exit 2
dir=$(device shell mktemp -d /data/local/tmp/rhk.XXXXXX | tr -d '\r')
[[ "$dir" =~ ^/data/local/tmp/rhk\.[a-zA-Z0-9]{6}$ ]] || exit 2
trap 'device shell "rm -f $dir/test && rmdir $dir"' EXIT
device push "$exe" "$dir/test"
device shell "chmod 700 $dir/test && TMPDIR=$dir $dir/test --test-threads=1"
