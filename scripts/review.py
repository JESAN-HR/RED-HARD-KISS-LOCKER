"""Only include reviewed documentation and explicitly named sanitized evidence."""
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
import hashlib
import re

from source import HANDOFF, NAME, inputs
HANDOFF.mkdir(parents=True, exist_ok=True)
archive = HANDOFF / (NAME + "-REVIEW.zip")
files = [Path(n) for n, _, _ in inputs() if n.startswith("docs/") or n.endswith(".md") or n == "LICENSE"]
for f in files:
    assert f.is_file() and not f.is_symlink() and f.stat().st_size < 1_000_000
    if f.suffix != '.png':
        body=f.read_text()
        assert not re.search(r'/home/|/Users/|[A-Z]:\\Users\\|BEGIN [A-Z ]*PRIVATE KEY|androidboot\.|@unknown|syntheticTestSecret',body),f
        for line in body.splitlines():
            if re.search(r'[0-9a-f]{64}',line):
                assert 'RED-HARD-KISS-LOCKER-' in line or f == Path('docs/RELEASE.md'),f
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
