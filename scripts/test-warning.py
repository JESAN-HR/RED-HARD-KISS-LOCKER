"""Fresh Xvfb only. Never save a frame with a key, password, or path."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time
from PIL import ImageGrab

assert os.environ.get("RHK_XVFB") == "1"


def x(*args):
    return subprocess.check_output(["xdotool", *map(str, args)])


def click(px, py):
    x("mousemove", px, py)
    time.sleep(.13)
    x("mousedown",1)
    time.sleep(.15)
    x("mouseup",1)
    time.sleep(.45)


def enter(px, py, value):
    click(px, py)
    x("key","ctrl+a")
    subprocess.run(["xdotool", "type", "--delay", "12", "--file", "-"], input=value.encode(), check=True)


def pixel(px, py):
    return ImageGrab.grab(bbox=(px, py, px+1, py+1)).getpixel((0, 0))


def wait_for(predicate, seconds=8):
    deadline=time.monotonic()+seconds
    while not predicate():
        assert time.monotonic()<deadline, "Timed out waiting for UI"
        time.sleep(.1)


with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    for k in ("HOME", "XDG_CONFIG_HOME", "XDG_RUNTIME_DIR", "XDG_CACHE_HOME"):
        os.environ[k] = tmp
    for k in ("WAYLAND_DISPLAY", "WAYLAND_SOCKET", "DBUS_SESSION_BUS_ADDRESS"):
        os.environ.pop(k, None)
    config = root / "red-hard-kiss-locker"
    config.mkdir()
    appearance = dict(dark=True, glass=True, opacity=20, blur=False)
    (config / "appearance.json").write_text(json.dumps(appearance))
    secret = "synthetic test credential"
    path = root / "trial.rhk"
    opaque = (22,23,29)
    active = (202,29,62)
    compositor = subprocess.Popen(["xcompmgr","-n"])
    time.sleep(.5)
    app = subprocess.Popen(["target/release/red-hard-kiss-locker"])
    try:
        time.sleep(3)
        win=x("search","--name","^RED-HARD-KISS-LOCKER$").splitlines()[0].decode()
        x("windowfocus",win)
        click(80,235)
        idle=pixel(809,610)
        assert idle!=opaque

        def review():
            click(452,313)
            assert pixel(809,610)==opaque
            enter(324,194,str(path))
            enter(320,268,secret)
            enter(320,334,secret)
            click(320,507)
            x("mousemove",930,630)
            time.sleep(.4)
            assert pixel(809,610)==opaque and pixel(253,490)!=active
            wait_for(lambda: pixel(251,214)==(48,49,57))

        review()
        # Verify disabled by click, Enter and modified Enter before and during review.
        for count in range(4):
            click(342,490)
            x("key","Return","ctrl+Return")
            time.sleep(.3)
            assert app.poll() is None and not path.exists()
            assert pixel(253,490)!=active
            click(255,[253,292,341,390][count])
        x("mousemove",930,630)
        wait_for(lambda:pixel(253,490)==active)
        click(306,210)
        wait_for(lambda:pixel(253,490)!=active)
        assert pixel(809,610)==opaque
        click(274,126)
        wait_for(lambda:pixel(253,490)==active)
        print("PASS blank and partial click/Enter, all four selected, offline notice round trip",flush=True)
        x("windowsize",win,415,490)
        time.sleep(.6)
        x("mousemove",275,405,"click","--repeat",10,5)
        time.sleep(.65)
        assert app.poll() is None and not path.exists()
        # The compact form must scroll far enough to reach its primary action.
        colors=ImageGrab.grab(bbox=(18,210,399,485)).convert("RGB").getcolors(200000)
        assert sum(count for count,color in colors if color==active)>500, "Compact action unreachable"
        x("windowsize",win,1000,685)
        time.sleep(.65)
        x("key","Escape")
        time.sleep(.6)
        assert not path.exists() and pixel(809,610)==idle
        click(80,235)
        review()
        # Confirm a fresh attempt still requires four independent answers.
        click(255,253)
        for y in (292,341,390):
            click(255,y)
        x("mousemove",930,630)
        wait_for(lambda:pixel(253,490)==active)
        click(342,490)
        wait_for(path.is_file,25)
        wait_for(lambda:pixel(809,610)==idle,25)
        assert json.loads((config / "appearance.json").read_text())==appearance
        assert len(list(root.glob("*.rhk")))==1
        for f in config.iterdir():
            if f.is_file():
                assert secret.encode() not in f.read_bytes()
        print("PASS compact scroll, Escape clears answers, 20% restored, one new vault, preferences clean")
    finally:
        app.terminate()
        app.wait()
        compositor.terminate()
        compositor.wait()
