#!/bin/bash
set -euo pipefail
a="${RHK_RELEASE_WORK:-$PWD/.tools/public-alpha}"
n=RED-HARD-KISS-LOCKER
id=red-hard-kiss-locker
out="${RHK_LINUX_OUT:-$PWD/dist/github-alpha/private/LINUX}"
d="$out/$n-amd64.deb"
img="$out/$n-x86_64.AppImage"
t="$out/$n-linux-x86_64.tar.gz"
mkdir -p "$a/verify"
lab=$(mktemp -d "$a/verify/linux.XXXXXX")
echo "$lab" > "$a/last-lab"
cd "$lab"
dpkg-deb -R "$d" deb
(cd deb && md5sum -c DEBIAN/md5sums)
diff -qr "$a/deb" deb
cmp "$a/linux/rhk-guard" "deb/usr/lib/$id/rhk-guard"
for hook in postinst prerm postrm; do sh -n "deb/DEBIAN/$hook"; done
test ! -e deb/usr/share/polkit-1/actions/org.rhk.locker.policy
test -f deb/usr/lib/systemd/user/sockets.target.wants/rhk-prompt.socket
grep -qx 'SocketMode=0666' deb/usr/lib/systemd/user/rhk-prompt.socket
grep -qx 'ListenStream=%t/rhk-prompt.sock' deb/usr/lib/systemd/user/rhk-prompt.socket
grep -q 'StandardInput=socket' deb/usr/lib/systemd/user/rhk-prompt@.service
grep -q 'rhk-guard %i' deb/usr/lib/systemd/system/rhk-guard@.service
ldd -r "deb/usr/lib/$id/rhk-guard" >guard-deps
if grep -qE 'not found|undefined symbol' guard-deps; then exit 1; fi
dpkg-deb -f "$d" Package Architecture Version Depends
apt-get -s -o Debug::NoLocking=yes install "$d" >"$a/apt-sim.log" 2>&1
grep -E 'red-hard-kiss-locker' "$a/apt-sim.log"|tail -3
gzip -t "$t"
tar -xzf "$t"
diff -qr "$a/portable/$n" "$n"
"$img" --appimage-extract >"$a/extract.log"
diff -qr --no-dereference "$a/AppDir" squashfs-root
test "$(readlink squashfs-root/.DirIcon)" = "$id.png"
for p in deb/usr/share/applications/$id.desktop squashfs-root/$id.desktop "$n/$id.desktop";do desktop-file-validate "$p";done
for bin in "$n" deb/usr/bin squashfs-root/usr/bin; do
 for cmd in $id rhk;do
  cmp "$a/linux/$cmd" "$bin/$cmd"
  if grep -aq '/home/' "$bin/$cmd"; then exit 1; fi
  test -x "$bin/$cmd"
  ldd -r "$bin/$cmd" >deps
  if grep -qE 'not found|undefined symbol' deps;then exit 1;fi
  if readelf -d "$bin/$cmd" |grep -E 'RPATH|RUNPATH';then exit 1;fi
  readelf -V "$bin/$cmd" | grep -o 'GLIBC_[.0-9]*' | sort -Vu | tail -1
 done
done
echo "PASS archive contents, ELF imports, modes and desktop entries"
"$img" --appimage-extract-and-run --cli demo
deb/usr/bin/rhk demo
echo "PASS AppImage and Debian command-line demos"
cmp "$n/DISCLAIMER.md" "$a/docs/DISCLAIMER.md"
cmp "$n/LICENSE" "$a/docs/LICENSE"
echo "PASS notice and license"
