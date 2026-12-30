"""Independently check both handoffs, their common revision and the saved pixel matrix."""
from hashlib import sha256
from io import BytesIO
from pathlib import Path
import os
import re
from zipfile import ZipFile

from PIL import Image

from source import HANDOFF, NAME, ROOT, inputs, snapshot, verify, check, require


def check_images(archive):
    for mode in ("x11", "kwin-x11", "wayland", "kwin"):
        controls = set()
        samples = []
        for pct in (30, 50, 70, 85, 100):
            name = f"docs/evidence/glass/{mode}-{pct}.png"
            with Image.open(BytesIO(archive.read(name))) as image:
                require(image.size == (1280, 880), name)
                pixels = image.convert("RGB")
                red = (202, 29, 62)
                # The client origin can change between compositor runs.
                x, y = next((x, y) for y in range(165, 430) for x in range(20, 430)
                            if pixels.getpixel((x, y)) == pixels.getpixel((x+143, y)) == red)
                dx = next(i for i in range(x-18, x+1) if pixels.getpixel((i, y+9)) == red)-21
                dy = y-165
                controls.add((pixels.getpixel((dx+30, dy+185)), pixels.getpixel((dx+281, dy+341))))
                rgb = pixels.getpixel((dx+813, dy+606))
                expected = tuple(round((bg*(100-pct)+panel*pct)/100)
                                 for bg, panel in zip((69, 38, 92), (22, 23, 29)))
                require(max(abs(a-b) for a, b in zip(rgb, expected)) <= 3, name)
                samples.append(rgb)
        require(len(controls) == 1 and next(iter(controls))[0] == red, mode+" controls")
        require(len(set(samples)) == 5, mode+" opacity")
        print("PASS", mode, samples, "stable controls")


os.chdir(ROOT)
files = list(inputs())
check(files)
revision = snapshot(files)
source = HANDOFF / (NAME+"-SOURCE.zip")
review = HANDOFF / (NAME+"-REVIEW.zip")
verify(source, files)
with ZipFile(source) as src, ZipFile(review) as rev:
    require(rev.testzip() is None, "Review CRC failure")
    names = rev.namelist()
    require(len(names) == len(set(names)), "Duplicate review entry")
    required = {n for n, _, _ in files if n.startswith("docs/") or n.endswith(".md") or n == "LICENSE"}
    require(set(names) == required, f"Review inventory mismatch: {set(names) ^ required}")
    for name in names:
        data = rev.read(name)
        require(data and data == src.read(NAME+"/"+name), "Different or empty evidence: "+name)
        if name.endswith(".md"):
            for link in re.findall(r'\]\(([^)]+)\)', data.decode()):
                path = link.split("#", 1)[0]
                if path and "://" not in path:
                    require((ROOT / name).parent.joinpath(path).resolve().relative_to(ROOT).as_posix()
                            in required, f"Unresolved review link {name} {link}")
    require(revision in rev.read("CODEX_REPORT.md").decode(), "Wrong report revision")
    require(revision in rev.read("docs/evidence/alpha.txt").decode(), "Wrong smoke-test revision")
    check_images(rev)
print("PASS", len(files), "source and", len(names), "review entries, CRC, links and implementation", revision)
for path in [source, review]:
    line = sha256(path.read_bytes()).hexdigest()+"  "+path.name
    path.with_suffix(".zip.sha256").write_text(line+"\n")
    print(line)
