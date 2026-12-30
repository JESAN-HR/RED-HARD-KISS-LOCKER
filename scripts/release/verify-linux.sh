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
cmp "$a/linux/rhk-brave-guard" "deb/usr/lib/$id/rhk-brave-guard"
for hook in postinst prerm postrm; do sh -n "deb/DEBIAN/$hook"; done
python3 - <<'PYTHON'
import xml.etree.ElementTree as ET
root=ET.parse("deb/usr/share/polkit-1/actions/org.rhk.locker.policy")
assert root.find("action").attrib["id"]=="org.rhk.locker.open-brave"
assert root.findtext("action/defaults/allow_active")=="auth_self"
PYTHON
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
