#!/bin/bash
set -euo pipefail
. scripts/release/paths.sh
a="$PWD/.tools/public-alpha"
mkdir -p "$a/win"
t=x86_64-pc-windows-gnu
for p in red-hard-kiss-locker locker; do
 x=$p; if [ "$p" = locker ]; then x=rhk; fi
 x86_64-w64-mingw32-windres --input-format=rc --output-format=coff --target=pe-x86-64 -i "$a/$x.rc" -o "$a/$x.o"
 cargo rustc --locked --offline --release --target "$t" -p "$p" --bin "$x" -- -C link-arg="$a/$x.o"
 cp "$CARGO_TARGET_DIR/$t/release/$x.exe" "$a/win/"
done
a=$PWD/.tools/public-alpha
mkdir -p dist/github-alpha/private/WINDOWS
cp scripts/release/setup.nsi "$a/"
cp "${NSIS_COPYRIGHT:-/usr/share/doc/nsis/copyright}" "$a/NSIS-NOTICES.txt"
n=RED-HARD-KISS-LOCKER
out="$PWD/dist/github-alpha/private/WINDOWS"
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
Only launches made through this app are gated. Originals remain readable.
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
makensis -V3 "$a/setup.nsi"
seven=$(command -v 7z)
"$seven" t "$out/$n-SETUP.exe"
"$seven" x -y "-o$a/setup-contents" "$out/$n-SETUP.exe"
