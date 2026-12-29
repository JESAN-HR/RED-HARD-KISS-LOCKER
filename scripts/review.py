"""Only include reviewed documentation and explicitly named sanitized evidence."""
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
import hashlib
import re

archive = Path("RED-HARD-KISS-LOCKER-REVIEW.zip")
files = [Path(s) for s in ("CODEX_REPORT.md","PLAN.md","README.md","SECURITY.md","CONTRIBUTING.md","LICENSE")]
files.extend(Path("docs",s+".md") for s in
             ("ARCHITECTURE","DEPENDENCIES","PLATFORMS","RECOVERY","THREAT-MODEL","UNINSTALL","VAULT-FORMAT"))
files.extend(Path("docs/evidence",s) for s in
             ("apk.txt","android.txt","dark.png","install.txt","linux-vm.txt","offline.txt","rust.txt","vault.png","xvfb.txt","checksums.txt"))
files.extend(Path("docs/evidence",s+".txt") for s in ("glass","ubuntu","source","emulator"))
files.extend(Path("docs/evidence/glass", f"{mode}-{pct}.png")
             for mode in ("x11", "kwin-x11", "wayland", "kwin")
             for pct in (30, 50, 70, 85, 100))
files.extend(Path("docs/evidence/glass", name) for name in
             ("x11-idle.png", "kwin-x11-before.png", "kwin-x11-blur.png", "fallback-compact.png"))
for f in files:
    assert f.is_file() and not f.is_symlink() and f.stat().st_size < 1_000_000
    if f.suffix != '.png':
        body=f.read_text()
        assert not re.search(r'/home/|/Users/|[A-Z]:\\Users\\|BEGIN [A-Z ]*PRIVATE KEY|androidboot\.|@unknown|syntheticTestSecret',body),f
        for line in body.splitlines():
            if re.search(r'[0-9a-f]{64}',line):
                assert 'RED-HARD-KISS-LOCKER-' in line,f
with ZipFile(archive,'w',compression=ZIP_DEFLATED) as z:
    for f in files:
        z.write(f)
with ZipFile(archive) as z:
    assert z.testzip() is None
    assert sorted(z.namelist())==sorted(str(f) for f in files)
    for f in files:
        assert z.read(str(f))==f.read_bytes()
print(f'PASS {len(files)} allowlisted entries, CRC and byte comparisons')
print(hashlib.sha256(archive.read_bytes()).hexdigest(),archive.name)
