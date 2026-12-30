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
assert mode in ("x11", "wayland", "opaque", "kwin", "kwin-x11")
managed = mode in ("wayland", "kwin", "kwin-x11")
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
    win = re.findall(r"window id (\d+)", (out / "weston.log").read_text())[-1]
    x("windowmove", win, 0, 0, "windowfocus", win)
    env = dict(os.environ, WAYLAND_DISPLAY="rhk-test", GDK_BACKEND="wayland", XDG_SESSION_TYPE="wayland")
    del env["DISPLAY"]  # Both clients must use native Wayland, with no XWayland path.
    return env


def kwin(home):
    # A nested compositor with its own private session bus and no service activation.
    config = home / "bus.conf"
    config.write_text(f"""<busconfig><type>session</type><listen>unix:path={home}/bus</listen>
<policy context="default"><allow send_destination="*"/><allow receive_sender="*"/>
<allow own="*"/></policy></busconfig>""")
    bus = start("dbus-daemon", "--config-file=" + str(config), "--print-address=1", "--nofork",
                stdout=subprocess.PIPE, text=True)
    os.environ["DBUS_SESSION_BUS_ADDRESS"] = bus.stdout.readline().strip()
    assert os.environ["DBUS_SESSION_BUS_ADDRESS"].startswith("unix:")
    (home / "kwinrc").write_text("[Plugins]\nblurEnabled=true\n[Compositing]\nBackend=OpenGL\n")
    if mode == "kwin-x11":
        proc = start("kwin_x11", env=dict(os.environ, KWIN_COMPOSE="O2", XDG_SESSION_TYPE="x11"))
        time.sleep(3)
        assert proc.poll() is None
        supported = subprocess.check_output(["xprop", "-root", "_KDE_NET_WM_BLUR_BEHIND_REGION"], text=True)
        print("X11 blur capability", supported.strip())
        return os.environ.copy()
    proc = start("kwin_wayland", "--x11-display", os.environ["DISPLAY"], "--width", "1280",
                 "--height", "880", "-s", "rhk-test", "--no-lockscreen", "--no-global-shortcuts",
                 "--no-kactivities", env=dict(os.environ, KWIN_COMPOSE="O2"))
    time.sleep(3)
    assert proc.poll() is None
    tree = subprocess.check_output(["xwininfo", "-root", "-tree"], text=True)
    win = re.search(r"(0x[0-9a-f]+).*1280x880", tree).group(1)
    x("windowmove", win, 0, 0, "windowfocus", win)
    env = dict(os.environ, WAYLAND_DISPLAY="rhk-test", GDK_BACKEND="wayland", XDG_SESSION_TYPE="wayland")
    del env["DISPLAY"]
    return env


def locate():
    global dx, dy
    # Keep the opacity sample area free of app rows and real installed names.
    proc = start("target/release/red-hard-kiss-locker", env={**clients,"XDG_DATA_DIRS":str(home),"XDG_DATA_HOME":str(home)})
    time.sleep(1.6)
    assert proc.poll() is None
    if not managed:
        win = x("search", "--name", "^RED-HARD-KISS-LOCKER$").splitlines()[0]
        dx, dy = 140, 94
        x("windowmove", win, dx, dy, "windowfocus", win)
    else:
        # Locate the fixed crimson navigation button in the positioned window.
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
        if managed:
            clients = kwin(home) if mode.startswith("kwin") else weston(home)
            desktop = capture()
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
        has_blur = False
        if mode.startswith("kwin"):
            slide(30)
            clear = capture("before")
            click(924, 304)
            time.sleep(1.7)
            if mode == "kwin-x11":
                win = x("search", "--name", "^RED-HARD-KISS-LOCKER$").splitlines()[0]
                print("Window blur request", subprocess.check_output(
                    ["xprop", "-id", win, "_KDE_NET_WM_BLUR_BEHIND_REGION"], text=True).strip())
            blurred = capture("blur")
            if json.loads(pref.read_text())["blur"]:
                has_blur = True
                # Count sharp edges in terminal lettering. Ignore the compositor's
                # low-amplitude grain, which is also present on a plain blurred surface.
                # The installed-app empty state occupies y=500..520. Only count
                # the exposed terminal lettering below the foreground label.
                def detail(im):
                    return sum(abs(sample(im, i, j)[0] - sample(im, i+1, j)[0]) > 15
                               for i in range(251, 743) for j in range(545, 640))
                print("Sharp background edges before and after blur", detail(clear), detail(blurred))
                assert detail(clear) > 100 and detail(blurred) < detail(clear) * .1
                assert sample(clear, 30, 185) == sample(blurred, 30, 185)
                click(924, 304)
                time.sleep(1.7)
                assert not json.loads(pref.read_text())["blur"]
                assert detail(capture()) > .9 * detail(clear)
                print("PASS", mode, "native background blur and restoration")
            else:
                print("SKIP", mode, "blur unavailable from this compositor")
        for n in (30, 50, 70, 85, 100):
            slide(n)
            im = capture(n)
            print(mode, n, "pixel", sample(im))
            expect(im, 100 if mode == "opaque" else n)
            assert sample(im, 30, 185) == sample(idle, 30, 185) == (202, 29, 62)
            assert sample(im, 281, 341) == sample(idle, 281, 341)
        print("PASS", mode, "live slider and control colors")
        # Observe the background *before* releasing the mouse.
        x("mousemove", dx+931, dy+226, "mousedown", 1)
        time.sleep(.16)
        x("mousemove", dx+682, dy+226)
        time.sleep(.35)
        expect(ImageGrab.grab(), 100 if mode == "opaque" else 20)
        x("mouseup", 1)
        time.sleep(.35)
        slide(20)
        expect(capture(), 100 if mode == "opaque" else 20)
        click(923, 163)  # Glass Mode
        expect(capture(), 100)
        assert not json.loads(pref.read_text())["glass"]
        click(800, 347 if has_blur else 373)  # reset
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
        if has_blur and mode == "kwin-x11":
            win = x("search", "--name", "^RED-HARD-KISS-LOCKER$").splitlines()[0]
            def requested():
                return "(CARDINAL)" in subprocess.check_output(
                    ["xprop", "-id", win, "_KDE_NET_WM_BLUR_BEHIND_REGION"], text=True)
            click(944, 52)
            click(924, 304)
            time.sleep(1.8)
            assert requested()
            click(813, 606)
            click(332, 349)
            time.sleep(1.8)
            assert not requested()
            expect(capture(), 100)
            click(80, 184)
            time.sleep(1.8)
            assert requested()
            click(944, 52)
            click(924, 304)
            time.sleep(1.8)
            click(813, 606)
            assert not requested()
            print("PASS blur suspended during password setup, restored on exit")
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
        if not managed:  # plain Xvfb has no focus-follows-click window manager
            x("windowfocus", x("search", "--name", "^Local terminal$").splitlines()[0])
        time.sleep(.6)
        assert (home / "background-click").is_file()
        assert locker.poll() is None
        if managed:
            # The compositor raises the terminal. Close this disposable test client to
            # expose the locker's surface over the previously sampled desktop.
            terminal.terminate()
            terminal.wait(timeout=8)
            time.sleep(.8)
            under = desktop
            resumed = capture()
            expect(resumed, 30)
            assert sample(resumed, 30, 185) == (202, 29, 62)
        else:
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
