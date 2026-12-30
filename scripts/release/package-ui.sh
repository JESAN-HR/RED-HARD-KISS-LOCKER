#!/bin/bash
set -euo pipefail
a="${RHK_RELEASE_WORK:-$PWD/.tools/public-alpha}"
n=RED-HARD-KISS-LOCKER
img="${RHK_LINUX_OUT:-$PWD/dist/github-alpha/private/LINUX}/$n-x86_64.AppImage"
pkg=$(cat "$a/last-pkg")
lab=$(cat "$a/last-lab")
for type in "$@";do
 trial=$(mktemp -d "$a/verify/ui-$type.XXXXXX")
 mkdir -p "$trial"/{.tools,scripts,target,tmp}
 cp scripts/{env.sh,ui-test.py,test-ui.sh,test-warning.py} "$trial/scripts/"
 for t in display kwin ubuntu bin cargo rustup;do ln -s "$PWD/.tools/$t" "$trial/.tools/$t";done
 mode=plain
 case "$type" in
  image)
    mkdir "$trial/target/release"
    printf '#!/bin/sh\nexec "%s" --appimage-extract-and-run "$@"\n' "$img" > "$trial/target/release/red-hard-kiss-locker"
    printf '#!/bin/sh\nexec "%s" --appimage-extract-and-run --cli "$@"\n' "$img" > "$trial/target/release/rhk"
    chmod 755 "$trial/target/release/"*
    mode=glass
    ;;
  deb) ln -s "$pkg/usr/bin" "$trial/target/release";;
  tar) ln -s "$lab/$n" "$trial/target/release";mode=glass;;
  *) exit 1;;
 esac
 echo "START $type"
 TMPDIR=/tmp timeout 115 "$trial/scripts/test-ui.sh" "$mode" >"$a/package-$type.log" 2>&1 || { tail -18 "$a/package-$type.log";exit 1; }
 grep PASS "$a/package-$type.log"
 echo "PASS $type GUI from package"
done
