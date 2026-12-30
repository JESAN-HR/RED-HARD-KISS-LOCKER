#!/usr/bin/env bash
# Build a separate local testing edition without touching a reviewed release.
set -euo pipefail
cd "$(dirname "$0")/.."
export RHK_SYSROOT="${RHK_SYSROOT:-$PWD/.tools/alpha/jammy/root}"
export RHK_RELEASE_WORK="${RHK_RELEASE_WORK:-$PWD/.tools/linux-preview/packages}"
export RHK_LINUX_OUT="${RHK_LINUX_OUT:-$PWD/dist/linux-test/kiss-0.2}"
export RHK_DEB_VERSION="${RHK_DEB_VERSION:-0.1.0~alpha2}"
mkdir -p "$RHK_RELEASE_WORK" "$RHK_LINUX_OUT"
cp "${RHK_RUNTIME:-$PWD/.tools/public-alpha/runtime-x86_64}" "$RHK_RELEASE_WORK/runtime-x86_64"
scripts/release/prepare.sh
scripts/release/linux.sh
scripts/release/verify-linux.sh
n=RED-HARD-KISS-LOCKER
install -m 755 "$RHK_RELEASE_WORK/linux/red-hard-kiss-locker" "$RHK_LINUX_OUT/$n"
cp DISCLAIMER.md LICENSE "$RHK_LINUX_OUT/"
cp "$RHK_RELEASE_WORK/RUST-NOTICES.txt" "$RHK_LINUX_OUT/THIRD-PARTY-NOTICES.txt"
cd "$RHK_LINUX_OUT"
sha256sum "$n" "$n-amd64.deb" "$n-linux-x86_64.tar.gz" "$n-x86_64.AppImage" DISCLAIMER.md LICENSE THIRD-PARTY-NOTICES.txt > SHA256SUMS
sha256sum -c SHA256SUMS
