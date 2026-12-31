#!/bin/bash
set -eu
. scripts/release/paths.sh
export CARGO_TARGET_DIR="$CARGO_TARGET_DIR-linux"
mkdir -p "${RHK_RELEASE_WORK:-$PWD/.tools/public-alpha}/linux" "${RHK_LINUX_OUT:-$PWD/dist/github-alpha/private/LINUX}"
a="${RHK_RELEASE_WORK:-$PWD/.tools/public-alpha}"
for p in red-hard-kiss-locker locker rhk-guard; do
 x=$p; if [ "$p" = locker ]; then x=rhk; fi
 cargo rustc --offline --locked --release -p "$p" --bin "$x" -- -C linker="$PWD/scripts/release/linker.sh" -C linker-flavor=gcc
 cp "$CARGO_TARGET_DIR/release/$x" "$a/linux/"
 readelf -V "$a/linux/$x" | grep -o 'GLIBC_[.0-9]*' | sort -Vu | tail -2
done
umask 022
n=RED-HARD-KISS-LOCKER
id=red-hard-kiss-locker
a="${RHK_RELEASE_WORK:-$PWD/.tools/public-alpha}"
out="${RHK_LINUX_OUT:-$PWD/dist/github-alpha/private/LINUX}"
d="$a/deb"
app="$a/AppDir"
tarbase="$a/portable/$n"
mkdir -p "$d"/{DEBIAN,usr/bin,usr/share/{applications,icons/hicolor/{scalable,256x256}/apps,doc/red-hard-kiss-locker}} "$app" "$tarbase"
install -m 755 "$a/linux/"{red-hard-kiss-locker,rhk} "$d/usr/bin/"
install -Dm755 "$a/linux/rhk-guard" "$d/usr/lib/$id/rhk-guard"
install -Dm644 scripts/release/rhk-guard@.service "$d/usr/lib/systemd/system/rhk-guard@.service"
mkdir -p "$d/usr/lib/systemd/user/sockets.target.wants"
install -m644 scripts/release/rhk-prompt{.socket,@.service} "$d/usr/lib/systemd/user/"
ln -sfn ../rhk-prompt.socket "$d/usr/lib/systemd/user/sockets.target.wants/rhk-prompt.socket"
for hook in postinst prerm postrm; do
    install -m755 "scripts/release/guard-$hook.sh" "$d/DEBIAN/$hook"
done
install -m 644 "$a/$id.svg" "$d/usr/share/icons/hicolor/scalable/apps/"
install -m 644 "$a/$id.png" "$d/usr/share/icons/hicolor/256x256/apps/"
install -m 644 "$a/docs/"* "$d/usr/share/doc/$id/"
cp "$d/usr/share/doc/$id/LICENSE" "$d/usr/share/doc/$id/copyright"
cat >"$d/usr/share/applications/$id.desktop" <<'DESK'
[Desktop Entry]
Type=Application
Version=1.0
Name=RED-HARD-KISS-LOCKER
GenericName=Encrypted vault
Comment=Manage an offline vault and authenticated application shortcuts
Exec=red-hard-kiss-locker
Icon=red-hard-kiss-locker
Terminal=false
Categories=Utility;
Keywords=Vault;Encryption;Launcher;
DESK
desktop-file-validate "$d/usr/share/applications/$id.desktop"
cat >"$d/DEBIAN/control" <<END
Package: $id
Version: ${RHK_DEB_VERSION:-0.1.0~alpha1}
Section: utils
Priority: optional
Architecture: amd64
Maintainer: RED-HARD-KISS-LOCKER contributors
Installed-Size: $(du -sk "$d/usr"|cut -f1)
Depends: libc6 (>= 2.35), libgcc-s1, libegl1, libgl1, libwayland-client0, libwayland-egl1, libx11-6, libx11-xcb1, libxcb1, libxcursor1, libxext6, libxfixes3, libxi6, libxkbcommon0, libxkbcommon-x11-0, libxrandr2, libxrender1, systemd, polkitd, pkexec
Recommends: xdg-desktop-portal
Description: Offline encrypted vault and authenticated launcher (alpha)
 Includes an eframe desktop interface and the rhk command-line utility.
 Requires a graphical session with OpenGL for the desktop interface.
 Optional app locks use Linux execution checks and your KISS password.
 Unsupported applications remain explicitly marked as shortcuts.
END
(cd "$d"; find usr -type f -print0 | sort -z | xargs -0 md5sum >DEBIAN/md5sums)
dpkg-deb --build --root-owner-group -Zxz -z6 "$d" "$out/$n-amd64.deb"
install -m 755 "$d/usr/bin/"* "$tarbase/"
install -m 644 "$a/docs/"* "$a/$id.png" "$a/$id.svg" "$d/usr/share/applications/$id.desktop" "$tarbase/"
cat >"$tarbase/README.txt" <<'END'
RED-HARD-KISS-LOCKER 0.1.0-alpha for Linux x86-64

Read DISCLAIMER.md. Use disposable data. Keep vaults and recovery material outside the program
folder. From this folder run ./red-hard-kiss-locker or ./rhk demo.
The GUI needs glibc 2.35+, libgcc_s, X11 or Wayland, xkbcommon, OpenGL
and EGL. Desktop file selection uses an XDG portal. Full paths also work.
For optional menu integration, use an existing absolute program path in
the desktop entry Exec field and the absolute PNG path in Icon, then copy
the entry to ~/.local/share/applications. Use the .deb for managed setup.
To uninstall, close the program, remove that entry if installed, then remove
only the extracted program files. Keep your verified backups and credentials.
Launcher rules apply only inside the app. Originals stay readable.
END
tar --sort=name --owner=0 --group=0 --numeric-owner -C "$a/portable" -czf "$out/$n-linux-x86_64.tar.gz" "$n"
# The privileged integration is installed only through dpkg.
mkdir -p "$app/usr/share"
cp -a "$d/usr/bin" "$app/usr/"
cp -a "$d/usr/share/"{applications,icons,doc} "$app/usr/share/"
cp "$d/usr/share/applications/$id.desktop" "$a/$id.png" "$app/"
cp docs/APPIMAGE-NOTICES.txt "$app/usr/share/doc/$id/APPIMAGE-RUNTIME-LICENSE.txt"
ln -sfn "$id.png" "$app/.DirIcon"
cat > "$app/AppRun" <<'RUN'
#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
if [ "${1:-}" = --cli ]; then
    shift
    exec "$here/usr/bin/rhk" "$@"
fi
exec "$here/usr/bin/red-hard-kiss-locker" "$@"
RUN
chmod 755 "$app/AppRun"
for f in "$a/runtime-x86_64"; do
 digest=$(sha256sum "$f" | cut -d' ' -f1)

 test "$digest" = 617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46
done
mksquashfs "$app" "$a/fs.squashfs" -noappend -all-root -comp gzip -processors 2 -no-progress >"$a/squash.log"
img="$out/$n-x86_64.AppImage"
cat "$a/runtime-x86_64" "$a/fs.squashfs" >"$img"
chmod 755 "$img"
off=$("$img" --appimage-offset)
echo "SquashFS offset $off"
test "$off" = "$(stat -c %s "$a/runtime-x86_64")"
unsquashfs -o "$off" -s "$img" | head -8
"$img" --appimage-version
