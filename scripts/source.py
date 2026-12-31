"""Pack reviewed inputs, with original paths and Unix executable bits, from the working tree."""
import argparse
import hashlib
import os
from pathlib import Path
import re
import stat
import tempfile
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

NAME = "RED-HARD-KISS-LOCKER"
ROOT = Path(__file__).resolve().parents[1]
HANDOFF = Path(os.environ.get("RHK_HANDOFF_DIR",ROOT)).resolve()
JAR = "android/gradle/wrapper/gradle-wrapper.jar"
WRAPPER_SHA = "2db75c40782f5e8ba1fc278a5574bab070adccb2d21ca5a6e5ed840888448046"
DIST_SHA = "f397b287023acdba1e9f6fc5ea72d22dd63669d59ed4a289a29b1a76eee151c6"
BLOCKED = {".git", ".gradle", ".tools", "target", "dist", "build", ".kotlin", "jniLibs",
           ".aws", ".codex", ".agents", "__pycache__", "sdk", "ndk", "local.properties"}
TEXT = {"", ".md", ".properties", ".rs", ".toml", ".lock", ".java", ".gradle", ".kt",
        ".xml", ".txt", ".ps1", ".bat", ".py", ".sh", ".yml", ".nsi", ".service", ".socket", ".policy"}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def inputs():
    names = (ROOT / "scripts/source-files.txt").read_text().splitlines()
    require(names == sorted(set(names)), "Unsorted or duplicate archive inputs")
    for name in names:
        rel = Path(name)
        require(name and not rel.is_absolute() and rel.as_posix() == name and
                not set(rel.parts).intersection(BLOCKED | {".."}) and
                not any(t.startswith(".env") for t in rel.parts), name)
        path = ROOT / rel
        require(path.resolve() == path and path.is_file(), name)
        data = path.read_bytes()
        if name == JAR:
            require(hashlib.sha256(data).hexdigest() == WRAPPER_SHA, "Gradle wrapper mismatch")
        elif rel.suffix == ".png":
            require(rel.parts[:2] == ("docs", "evidence") and data.startswith(b"\x89PNG"), name)
        elif rel.suffix == ".ttf":
            require(rel.parent.as_posix() == "crates/desktop/assets", name)
        else:
            require((rel.suffix in TEXT or (rel.suffix == ".svg" and rel.parent == Path("docs/badges")))
                    and b"\0" not in data, name)
            body = data.decode()
            if not name.startswith("scripts/"):
                require(not re.search(r"/home/|/Users/|[A-Z]:\\Users\\", body), name)
            require(not re.search(r"-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----|gh[pousr]_[a-zA-Z0-9]{30,}|(?:AKIA|ASIA)[A-Z0-9]{16}", body), name)
            if rel.suffix == ".properties":
                require(not re.search(r"(?i)(password|secret|token|storeFile)\s*[=:]", body), name)
        yield name, data, stat.S_IMODE(path.stat().st_mode)


def snapshot(files):
    # The report can identify the code without a self-referential document hash.
    h = hashlib.sha256()
    for name, data, mode in files:
        if (not name.startswith("docs/") and not name.endswith(".md")) or name in {
            "DISCLAIMER.md", "docs/ANDROID-NOTICES.md", "docs/APPIMAGE-NOTICES.txt", "docs/APACHE-2.0.txt", "docs/DEPENDENCIES.md"
        }:
            h.update(name.encode() + b"\0" + (0o755 if mode & 0o111 else 0o644).to_bytes(2, "big") + hashlib.sha256(data).digest())
    return h.hexdigest()


def check(files):
    names = {f[0] for f in files}
    required = {JAR, "DISCLAIMER.md", "INSTALLATION.md", "docs/RELEASE.md", "docs/ANDROID-SIGNING.md",
                "docs/ANDROID-NOTICES.md", "docs/APACHE-2.0.txt", "docs/APPIMAGE-NOTICES.txt",
                "scripts/release/stage.py", "scripts/release/publish.py", "scripts/release/manifest.py", "Cargo.lock", "Cargo.toml", "android/gradlew", "android/gradlew.bat",
                "android/app/src/main/AndroidManifest.xml", "android/gradle/wrapper/gradle-wrapper.properties",
                "crates/bridge/src/lib.rs", "crates/desktop/assets/LATO-LICENSE.txt", "scripts/build-android.sh",
                "scripts/build-linux.sh", "scripts/build-windows.ps1", "scripts/source.py", "scripts/source-files.txt",
                "scripts/verify-handoff.py", "scripts/smoke-source.sh", "scripts/android-native.sh", "scripts/verify-apk.sh",
                "android/app/build.gradle", "android/build.gradle", "android/settings.gradle", "android/gradle.properties",
                "android/app/src/main/java/org/rhk/locker/MainActivity.kt", "crates/desktop/assets/Lato-Regular.ttf",
                "crates/desktop/assets/Lato-Bold.ttf", ".github/workflows/local-equivalent.yml", "LICENSE"}
    require(required <= names, f"Missing {required - names}")
    props = (ROOT / "android/gradle/wrapper/gradle-wrapper.properties").read_text().splitlines()
    require([s for s in props if s.startswith("distributionSha256Sum=")] == ["distributionSha256Sum="+DIST_SHA], "distribution hash")
    require([s for s in props if s.startswith("distributionUrl=")] == [r"distributionUrl=https\://services.gradle.org/distributions/gradle-8.11.1-bin.zip"], "distribution URL")
    for name, _, mode in files:
        if name.endswith(".sh") or name == "android/gradlew" or name.startswith("platform/linux/"):
            require(mode & 0o111, "Missing executable bit on "+name)
    # A future code addition must get an explicit allowlist decision.
    for folder in ["crates", "scripts", "platform", "android/app/src", "docs", ".github"]:
        for path in (ROOT / folder).rglob("*"):
            rel = path.relative_to(ROOT)
            if path.is_file() and not set(rel.parts).intersection(BLOCKED) and path.suffix != ".pyc":
                require(rel.as_posix() in names, "Unreviewed file: "+str(rel))


def verify(path, files):
    with ZipFile(path) as z:
        require(z.testzip() is None, "ZIP CRC")
        require(z.namelist() == [NAME+"/"+n for n, _, _ in files], "Archive inventory")
        for name, data, mode in files:
            info = z.getinfo(NAME+"/"+name)
            require(z.read(info) == data and stat.S_IMODE(info.external_attr >> 16) == mode, name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--id", action="store_true")
    args = parser.parse_args()
    files = list(inputs())
    check(files)
    print("Implementation SHA-256", snapshot(files))
    if args.id:
        raise SystemExit
    HANDOFF.mkdir(parents=True,exist_ok=True)
    dest = HANDOFF / (NAME+"-SOURCE.zip")
    if not args.check:
        with tempfile.TemporaryDirectory(dir=HANDOFF) as tmp:
            archive = Path(tmp) / dest.name
            with ZipFile(archive, "w") as z:
                for name, data, mode in files:
                    info = ZipInfo(NAME+"/"+name)
                    info.create_system = 3
                    info.external_attr = (stat.S_IFREG | mode) << 16
                    z.writestr(info, data, compress_type=ZIP_DEFLATED, compresslevel=9)
            verify(archive, files)
            archive.replace(dest)
    verify(dest, list(inputs()))
    print("PASS", len(files), "source files, bytes, modes and CRC")
    print(hashlib.sha256(dest.read_bytes()).hexdigest(), dest.name)
