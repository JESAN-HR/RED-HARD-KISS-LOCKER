#!/bin/bash
set -euo pipefail
a="${RHK_RELEASE_WORK:-$PWD/.tools/public-alpha}"
n=RED-HARD-KISS-LOCKER
deb="${RHK_LINUX_OUT:-$PWD/dist/github-alpha/private/LINUX}/$n-amd64.deb"
mkdir -p "$a/verify"
lab=$(mktemp -d "$a/verify/pkg.XXXXXX")
echo "$lab" > "$a/last-pkg"
mkdir -p "$lab"/{var/lib/dpkg/{updates,info,parts,triggers},var/log,home/test/vaults}
# Maintainer scripts run in this isolated chroot with no host systemd bus.
mkdir -p "$lab/bin"
cp -L /bin/sh "$lab/bin/sh"
cp -L /usr/bin/unlink "$lab/bin/unlink"
{ ldd /bin/sh; ldd /usr/bin/unlink; } | awk '{for(i=1;i<=NF;i++)if($i~/^\//)print $i}' | while read -r lib; do
    cp --parents -L "$lib" "$lab"
done
# A recorder inside the test root exercises the maintainer scripts without
# reaching a live system manager. Capture only fixed, synthetic unit names.
mkdir -p "$lab/run/systemd/system"
cat >"$lab/bin/systemctl" <<'STUB'
#!/bin/sh
printf '%s\n' "$*" >>/actions
STUB
chmod 755 "$lab/bin/systemctl"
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
cmp "$lab/usr/lib/red-hard-kiss-locker/rhk-guard" "$a/linux/rhk-guard"
test ! -d "$lab/etc/systemd/system/multi-user.target.wants"
test "$(cat "$lab/actions")" = daemon-reload
want="$lab/etc/systemd/system/multi-user.target.wants"
mkdir -p "$want"
ln -s /usr/lib/systemd/system/rhk-guard@.service "$want/rhk-guard@20001.service"
"$lab/usr/bin/rhk" demo
runpkg --remove red-hard-kiss-locker
printf '%s\n' daemon-reload 'stop rhk-guard@*.service' 'disable rhk-guard@20001.service' daemon-reload | cmp - "$lab/actions"
mv "$want/rhk-guard@20001.service" "$lab/recorded-instance"
echo "PASS no automatic enrollment, removal requested service stop and instance disable"
test ! -e "$lab/usr/bin/rhk"
test ! -e "$lab/usr/lib/red-hard-kiss-locker/rhk-guard"
test ! -e "$lab/usr/lib/systemd/system/rhk-guard@.service"
test ! -e "$lab/usr/share/polkit-1/actions/org.rhk.locker.policy"
test ! -e "$lab/usr/bin/red-hard-kiss-locker"
test ! -e "$lab/usr/share/applications/red-hard-kiss-locker.desktop"
sha256sum -c "$lab/before"
runpkg -i "$deb"
sha256sum -c "$lab/before"
echo "PASS isolated dpkg install, CLI demo, removal, reinstall and sentinel preservation"
test -f "$lab/usr/lib/systemd/user/sockets.target.wants/rhk-prompt.socket"
# Upgrade a disposable installation, including the retired per-account unit.
if [ -n "${RHK_PREVIOUS_DEB:-}" ]; then
    runpkg --remove red-hard-kiss-locker
    runpkg -i "$RHK_PREVIOUS_DEB"
    ln -s /usr/lib/systemd/system/rhk-brave@.service "$want/rhk-brave@20001.service"
    : > "$lab/actions"
    runpkg -i "$deb"
    test ! -e "$lab/usr/lib/red-hard-kiss-locker/rhk-brave-guard"
    test ! -L "$want/rhk-brave@20001.service"
    test ! -e "$lab/usr/share/polkit-1/actions/org.rhk.locker.policy"
    test ! -L "$want/rhk-guard@20001.service"
    grep -Fqx 'stop rhk-brave@*.service' "$lab/actions"
    grep -Fqx 'disable rhk-brave@20001.service' "$lab/actions"
    sha256sum -c "$lab/before"
    echo "PASS kiss 0.3 upgrade retired previous unit and retained opt-in enrollment"
fi
