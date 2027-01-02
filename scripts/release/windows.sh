#!/bin/bash
set -euo pipefail
. scripts/release/paths.sh
a="${RHK_RELEASE_WORK:-$PWD/.tools/public-alpha}"
mkdir -p "$a/win"
t=x86_64-pc-windows-gnu
for p in red-hard-kiss-locker locker; do
 x=$p; if [ "$p" = locker ]; then x=rhk; fi
 x86_64-w64-mingw32-windres --input-format=rc --output-format=coff --target=pe-x86-64 -i "$a/$x.rc" -o "$a/$x.o"
 cargo rustc --locked --offline --release --target "$t" -p "$p" --bin "$x" -- -C link-arg="$a/$x.o"
 cp "$CARGO_TARGET_DIR/$t/release/$x.exe" "$a/win/"
done
cp scripts/release/setup.nsi "$a/"
cp "${NSIS_COPYRIGHT:-/usr/share/doc/nsis/copyright}" "$a/NSIS-NOTICES.txt"
n=RED-HARD-KISS-LOCKER
out="${RHK_STAGE_DIR:-$PWD/dist/github-alpha}/private/WINDOWS"
mkdir -p "$out"
w="$a/portable-win/$n"
mkdir -p "$w"
install -m 755 "$a/win/red-hard-kiss-locker.exe" "$out/$n-PORTABLE.exe"
install -m 755 "$out/$n-PORTABLE.exe" "$a/win/rhk.exe" "$w/"
install -m 644 "$a/docs/"* "$w/"
cat > "$w/README.txt" <<'TXT'
RED-HARD-KISS-LOCKER 0.1.0-alpha | Windows x64 | Unsigned portable build

Extract this folder. Run RED-HARD-KISS-LOCKER-PORTABLE.exe for the GUI
or run .\rhk.exe demo from PowerShell for a local synthetic round trip.
Use a disposable Windows 10/11 x64 profile with OpenGL graphics drivers.
Windows execution remains untested. No separate MinGW DLL is required
by the import tables. No administrator privileges or policy setup needed.

Read DISCLAIMER.md. Keep vaults and backups outside this folder. Use only synthetic data.
To guard desktop windows, add a supported application and choose Enable
window guard. Enter your KISS PIN. Close KISS to keep it in the tray.
Right-click the tray icon for Open, Lock now, Settings or Exit. Exiting
requires your KISS launcher PIN. If the tray is unavailable, use the taskbar.
Windows may show briefly and already execute before minimization. The guard
does not stop background activity. Minimize or close a window to re-lock it.
Use Applications > Exit KISS and stop guarding before replacing files.
The portable build does not start at sign-in. Originals remain readable.
Close the application and remove these program files to uninstall.
Preferences remain in your user profile. Keep your recovery key separate.
TXT
python3 - "$out/$n-windows-x86_64.zip" "$w" <<'PY'
import sys,zipfile
from pathlib import Path
p=Path(sys.argv[2])
with zipfile.ZipFile(sys.argv[1],'w',zipfile.ZIP_DEFLATED,compresslevel=9) as z:
 for f in sorted(p.iterdir()):z.write(f,f.relative_to(p.parent))
with zipfile.ZipFile(sys.argv[1]) as z:
 assert z.testzip() is None and all(z.read(f'{p.name}/{f.name}')==f.read_bytes() for f in p.iterdir())
 print('PASS verified portable ZIP')
PY
makensis -V3 "-DOUTPUT_FILE=$out/$n-SETUP.exe" "$a/setup.nsi"
seven=$(command -v 7z)
# Some portable 7-Zip builds locate their codecs relative to the working directory.
cd "$(dirname "$seven")"
"$seven" l "$out/$n-SETUP.exe" > "$a/setup-list.txt"
if grep -q 'BadCmd=' "$a/setup-list.txt"; then
    echo "Unexpected NSIS opcode in installer inspection" >&2
    exit 1
fi
"$seven" t "$out/$n-SETUP.exe"
"$seven" x -y "-o$a/setup-contents" "$out/$n-SETUP.exe"
