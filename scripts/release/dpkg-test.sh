#!/bin/bash
set -euo pipefail
a="${RHK_RELEASE_WORK:-$PWD/.tools/public-alpha}"
n=RED-HARD-KISS-LOCKER
deb="${RHK_LINUX_OUT:-$PWD/dist/github-alpha/private/LINUX}/$n-amd64.deb"
mkdir -p "$a/verify"
lab=$(mktemp -d "$a/verify/pkg.XXXXXX")
echo "$lab" > "$a/last-pkg"
mkdir -p "$lab"/{var/lib/dpkg/{updates,info,parts,triggers},var/log,home/test/vaults}
db=$lab/var/lib/dpkg
# A private package database with just the required packages' installed versions.
dpkg-deb -f "$deb" Depends | sed -E 's/ \([^)]*\)//g;s/, /\n/g' | while read -r pkg; do
 touch "$db/info/$pkg.list"
 dpkg-query -W -f='Package: ${Package}\nStatus: ${Status}\nArchitecture: ${Architecture}\nVersion: ${Version}\nDescription: Local dependency fixture\nMaintainer: Test <test@example.invalid>\n\n' "$pkg"
done >"$db/status"
runpkg() {
 dpkg --root="$lab" --admindir="$db" --log="$lab/var/log/dpkg.log" --no-triggers "$@"
}
profile="$lab/home/test/vaults/sentinel.rhk"
printf '%s\n' 'synthetic preservation marker' >"$profile"
sha256sum "$profile" >"$lab/before"
runpkg -i "$deb"
cmp "$lab/usr/bin/red-hard-kiss-locker" "$a/linux/red-hard-kiss-locker"
cmp "$lab/usr/bin/rhk" "$a/linux/rhk"
test -f "$lab/usr/share/applications/red-hard-kiss-locker.desktop"
"$lab/usr/bin/rhk" demo
runpkg --remove red-hard-kiss-locker
test ! -e "$lab/usr/bin/rhk"
test ! -e "$lab/usr/bin/red-hard-kiss-locker"
test ! -e "$lab/usr/share/applications/red-hard-kiss-locker.desktop"
sha256sum -c "$lab/before"
runpkg -i "$deb"
sha256sum -c "$lab/before"
echo "PASS isolated dpkg install, CLI demo, removal, reinstall and sentinel preservation"
