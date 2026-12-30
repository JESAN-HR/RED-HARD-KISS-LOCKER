#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/env.sh
ndk=${ANDROID_NDK_HOME:-$PWD/.tools/sdk/android-ndk-r27c}
for spec in aarch64-linux-android:arm64-v8a x86_64-linux-android:x86_64; do
    target=${spec%:*}
    dest=android/app/src/main/jniLibs/${spec#*:}
    linker="$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin/${target}30-clang"
    var=${target^^}
    export "CARGO_TARGET_${var//-/_}_LINKER=$linker"
    export "CARGO_TARGET_${var//-/_}_RUSTFLAGS=--remap-path-prefix=$HOME=/build/user --remap-path-prefix=$PWD=/build/src -C link-arg=-Wl,-z,max-page-size=16384"
    cargo build --locked --offline -p locker-android --release --target "$target"
    mkdir -p "$dest"
    cp "${CARGO_TARGET_DIR:-target}/$target/release/liblocker_android.so" "$dest/"
done
python3 scripts/release/notices.py android/app/generated-notices/RUST-NOTICES.txt --android
