"""The only upload allowlist for the first alpha. Never enumerate dist for upload."""
from pathlib import Path
import os
import subprocess
import re

ROOT = Path(__file__).resolve().parents[2]
NAME = "RED-HARD-KISS-LOCKER"
REPO = "JESAN-HR/" + NAME
TAG = "v0.1.0-alpha"
PREFIX = NAME + "-" + TAG
BASE = "https://github.com/" + REPO
RELEASE = BASE + "/releases/tag/" + TAG
DOWNLOAD = BASE + "/releases/download/" + TAG + "/"
BLOB = BASE + "/blob/" + TAG + "/"
STAGE = Path(os.environ.get("RHK_STAGE_DIR", ROOT / "dist/github-alpha")).resolve()
PUBLIC = STAGE / "public"
PRIVATE = STAGE / "private"
PACKAGES = {
    "deb": ("LINUX", NAME+"-amd64.deb"),
    "appimage": ("LINUX", NAME+"-x86_64.AppImage"),
    "tar": ("LINUX", NAME+"-linux-x86_64.tar.gz"),
    "winzip": ("WINDOWS", NAME+"-windows-x86_64.zip"),
    "winexe": ("WINDOWS", NAME+"-PORTABLE.exe"),
}
HELD = {
    "setup": ("WINDOWS", NAME+"-SETUP.exe", "held for verification", "Native installation, launch, removal and vault preservation require a disposable Windows VM."),
    "debug": ("ANDROID", NAME+"-debug.apk", "internal test only", "Debug-signed and debuggable. Never distribute as a release APK."),
    "apk": ("ANDROID", NAME+"-release.apk", "held for verification", "Unsigned. Needs approved stable release signing and installed device tests."),
    "aab": ("ANDROID", NAME+"-release.aab", "internal test only", "Unsigned store input. Cannot install directly."),
}
BUNDLE = PREFIX+"-PUBLIC.zip"
SOURCE = PREFIX+"-SOURCE.zip"
NOTICES = "THIRD-PARTY-NOTICES.txt"
GUIDE = "INSTALLATION.md"
NOTES = "RELEASE_NOTES.md"
SUMS = "SHA256SUMS"
ASSETS = tuple(name for _,name in PACKAGES.values())+(BUNDLE,SOURCE,GUIDE,NOTES,NOTICES,SUMS)
TITLE = NAME+" "+TAG+" — First public alpha"


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def git(*args):
    return subprocess.check_output(["git",*args],cwd=ROOT,text=True).strip()


def check_origin():
    for option in ([],["--push"]):
        urls=git("remote","get-url",*option,"--all","origin").splitlines()
        require(len(urls)==1 and re.fullmatch(r"(?:https://github\.com/|git@github\.com:|ssh://git@github\.com/)"+re.escape(REPO)+r"(?:\.git)?",urls[0]),"Unexpected origin. Check repository identity locally.")
