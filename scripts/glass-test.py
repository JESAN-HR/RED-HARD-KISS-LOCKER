"""Exercise real compositor pixels and input with a disposable profile, inside Xvfb."""
import json
import re
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
from PIL import ImageGrab

assert os.environ["RHK_COMPOSITOR_LAB"] == "1"
mode = sys.argv[1]
assert mode in ("x11", "wayland", "opaque")
out = Path(".tools")
children = []


def start(*args, **kwargs):
    proc = subprocess.Popen(args, **kwargs)
    children.append(proc)
    return proc


def x(*args):
    return subprocess.check_output(["xdotool", *map(str, args)]).decode().strip()


def click(a, b):
    x("mousemove", a + dx, b + dy)
    time.sleep(.1)
    x("mousedown", 1)
    time.sleep(.12)
    x("mouseup", 1)
    time.sleep(.35)


def capture(name=None):
    x("mousemove", 1248, 852)
    time.sleep(.45)
    im = ImageGrab.grab()
    if name:
        im.save(out / (mode + "-" + str(name) + ".png"))
    return im


def weston(home):
    base = Path(shutil.which("weston")).resolve().parents[1]
    lib = base / "lib/x86_64-linux-gnu"
    modules = [*lib.glob("libweston-*/*.so"), *lib.glob("weston/*.so"), *base.glob("libexec/weston-*")]
    os.environ["WESTON_MODULE_MAP"] = ";".join(f"{p.name}={p}" for p in modules)
    os.environ["WESTON_DATA_DIR"] = str(base / "share/weston")
    ini = home / "weston.ini"
    ini.write_text(f"""[core]
idle-time=0
[shell]
client={base}/libexec/weston-desktop-shell
panel-position=none
locking=false
background-color=0xff15151f
""")
    proc = start("weston", "-B", "x11", "--renderer=pixman", "--width=1280", "--height=880",
                 "-S", "rhk-test", "--config=" + str(ini), "--log=" + str(out.resolve() / "weston.log"))
    time.sleep(2)
    assert proc.poll() is None, "see .tools/weston.log"
    win = re.search(r"window id (\d+)", (out / "weston.log").read_text()).group(1)
    x("windowmove", win, 0, 0, "windowfocus", win)
    env = dict(os.environ, WAYLAND_DISPLAY="rhk-test", GDK_BACKEND="wayland", XDG_SESSION_TYPE="wayland")
    del env["DISPLAY"]  # Both clients must use native Wayland, with no XWayland path.
    return env


def locate():
    global dx, dy
    proc = start("target/release/red-hard-kiss-locker", env=clients)
    time.sleep(1.6)
    assert proc.poll() is None
    if mode != "wayland":
        win = x("search", "--name", "^RED-HARD-KISS-LOCKER$").splitlines()[0]
        dx, dy = 140, 94
        x("windowmove", win, dx, dy, "windowfocus", win)
    else:
        # Locate the fixed crimson navigation button in Weston's positioned window.
        im = capture()
        pixels = im.load()
        for b in range(165, 430):
            for a in range(20, 430):
                if pixels[a, b] == (202, 29, 62) and pixels[a+143, b] == (202, 29, 62):
                    dy = b - 165
                    dx = next(i for i in range(a-18, a+1) if pixels[i, b+9] == (202, 29, 62)) - 21
                    print("Client origin", dx, dy)
                    return proc
        raise AssertionError("Could not locate the locker window")
    return proc


def sample(im, a=813, b=606):
    return im.getpixel((a + dx, b + dy))


def assert_color(got, expected):
    assert max(abs(a-b) for a,b in zip(got, expected)) <= 3, (got, expected)


def expect(im, value):
    bg = sample(under)
    assert_color(sample(im), tuple(round((v * value + bg[i] * (100 - value))/100)
                                   for i,v in enumerate((22, 23, 29))))


def slide(n):
    pos = round(683 + (n - 20) * 253 / 80)
    for _ in range(4):
        x("mousemove", dx + pos, dy + 226)
        time.sleep(.12)
        x("mousedown", 1)
        time.sleep(.22)
        x("mouseup", 1)
        time.sleep(.35)
        if pref.exists():
            saved = json.loads(pref.read_text())
            assert saved["glass"]
            if saved["opacity"] == n:
                return
            pos += (n - saved["opacity"]) * 3
    raise AssertionError(f"Could not set slider to {n}")


with tempfile.TemporaryDirectory() as path:
    home = Path(path)
    for k in ["HOME", "XDG_CONFIG_HOME", "XDG_RUNTIME_DIR", "XDG_CACHE_HOME"]:
        os.environ[k] = path
    pref = home / "red-hard-kiss-locker/appearance.json"
    try:
        clients = os.environ.copy()
        if mode == "wayland":
            clients = weston(home)
        elif mode == "x11":
            compositor = start("xcompmgr", "-n")
            time.sleep(.4)
            assert compositor.poll() is None
        terminal = start("python3", "scripts/glass-terminal.py", env=clients)
        time.sleep(1.6)
        assert terminal.poll() is None
        under = capture("under")
        locker = locate()
        idle = capture("idle")
        print("Initial", sample(idle), "terminal", sample(under))
        expect(idle, 100 if mode == "opaque" else 85)
        click(944, 52)
        capture("toolbar")
        for n in (30, 50, 70, 85, 100):
            slide(n)
            im = capture(n)
            print(mode, n, "pixel", sample(im))
            expect(im, 100 if mode == "opaque" else n)
            assert sample(im, 30, 185) == sample(idle, 30, 185) == (202, 29, 62)
            assert sample(im, 281, 341) == sample(idle, 281, 341)
        print("PASS", mode, "live slider and control colors")
        slide(20)
        expect(capture(), 100 if mode == "opaque" else 20)
        click(923, 163)  # Glass Mode
        expect(capture(), 100)
        assert not json.loads(pref.read_text())["glass"]
        click(800, 373)  # reset
        assert json.loads(pref.read_text()) == dict(dark=True, glass=True, opacity=85, blur=False)
        expect(capture(), 100 if mode == "opaque" else 85)
        slide(30)
        click(813, 606)
        click(813, 606)
        assert not (home / "background-click").exists()
        locker.terminate()
        locker.wait(timeout=8)
        time.sleep(.45)
        locker = locate()
        expect(capture(), 100 if mode == "opaque" else 30)
        print("PASS", mode, "minimum, disable, reset and restored preference")
        # Only sample pixels in memory from now on. Never save a credential view.
        click(332, 349)  # launcher setup
        form = capture()
        expect(form, 100)
        assert sample(form, 281, 341) != sample(idle, 281, 341)
        click(944, 52)  # appearance cannot open on top of a secret
        assert sample(capture(), 902, 226) == (22, 23, 29)
        click(80, 235)  # vault
        expect(capture(), 100 if mode == "opaque" else 30)
        click(452, 313)  # create shows the one-time key
        before = capture()
        expect(before, 100)
        assert sample(before, 281, 312) != (202, 29, 62)
        (home / "switch").touch()  # change the terminal underneath the running app
        after = capture()
        expect(after, 100)
        assert_color(after.getpixel((1211, 841)), (74, 201, 152))
        assert sample(before) == sample(after)
        click(80, 184)
        changed = capture()
        expected = (22, 23, 29) if mode == "opaque" else (58, 148, 115)
        assert_color(sample(changed), expected)
        assert json.loads(pref.read_text())["opacity"] == 30
        print("PASS", mode, "password and key views opaque, live desktop restored")
        click(813, 606)
        assert not (home / "background-click").exists()
        click(332, 349)
        expect(capture(), 100)
        # A real outside click must reach the other window and trigger focus lock.
        x("mousemove", 1210, 842, "click", 1)
        if mode != "wayland":  # plain Xvfb has no focus-follows-click window manager
            x("windowfocus", x("search", "--name", "^Local terminal$").splitlines()[0])
        time.sleep(.6)
        assert (home / "background-click").is_file()
        assert locker.poll() is None
        if mode == "wayland":
            # Weston raises the terminal, so return to the locker via Alt+Tab.
            x("key", "alt+Tab")
            time.sleep(.6)
        assert_color(sample(capture()), expected)
        print("PASS", mode, "no click-through, positive outside click and focus loss")
        if mode == "x11":
            compositor.terminate()
            compositor.wait(timeout=8)
            time.sleep(1.7)
            expect(capture(), 100)
            print("PASS x11 compositor loss fell back to opaque")
    finally:
        for child in reversed(children):
            if child.poll() is None:
                child.terminate()
                child.wait(timeout=8)
