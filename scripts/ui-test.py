"""Run inside xvfb-run with no real display or profile. Synthetic data only."""
import os, subprocess, tempfile, time, pathlib, json
import pexpect
from PIL import ImageGrab

base = pathlib.Path.cwd()
binary = base / 'target/release/red-hard-kiss-locker'
cli = base / 'target/release/rhk'
out = base / '.tools'
out.mkdir(exist_ok=True)
assert os.environ.get('RHK_XVFB')=='1'
def x(*args, data=None):
    return subprocess.check_output(['xdotool', *map(str,args)],input=data)
def click(a,b):
    x('mousemove',a,b,'click',1)
    time.sleep(.25)
def capture(file):
    time.sleep(.3)
    ImageGrab.grab(bbox=(0,0,1000,685)).save(out / file)
def type_input(text):
    x('type','--delay','15','--file','-',data=text.encode())
    time.sleep(.2)
with tempfile.TemporaryDirectory() as name:
    root=pathlib.Path(name)
    for k in ['HOME','XDG_CONFIG_HOME','XDG_RUNTIME_DIR']: os.environ[k]=name
    for k in ['DBUS_SESSION_BUS_ADDRESS','WAYLAND_DISPLAY','WAYLAND_SOCKET']:os.environ.pop(k,None)
    os.environ['XDG_DATA_DIRS']=os.environ['XDG_DATA_HOME']=name
    profile=root / 'red-hard-kiss-locker/launcher.json'
    profile.parent.mkdir()
    marker=root/'launched'
    exe=root/'fixture'
    exe.write_text('#!/bin/sh\necho called >> "' + str(marker) + '"\n')
    exe.chmod(0o700)
    secret='syntheticTestSecret'
    def run(args, prompts):
        proc=pexpect.spawn(str(cli),args,encoding='utf-8',timeout=12)
        for prompt in prompts:
            proc.expect_exact(prompt)
            proc.sendline(secret)
        proc.expect(pexpect.EOF);proc.close()
        assert proc.exitstatus == 0
    run(['launcher-create',str(profile)],['4+ characters):','Repeat passphrase:'])
    run(['add',str(profile),str(exe)],['empty cancels):'])
    vault=root/'private.rhk'
    proc=pexpect.spawn(str(cli),['create',str(vault)],encoding='utf-8',timeout=15)
    for prompt in ['12+ bytes):','Repeat passphrase:']:
        proc.expect_exact(prompt);proc.sendline(secret)
    proc.expect('[a-f0-9]{64}');key=proc.after
    proc.expect_exact("Retype saved recovery key:");proc.sendline(key)
    proc.expect(pexpect.EOF);proc.close()
    assert proc.exitstatus == 0
    sample=root/'example.txt'
    sample.write_text('Disposable marker for import')
    run(['import',str(vault),str(sample)],['Vault passphrase:'])
    compositor = None
    if os.environ.get("RHK_UI_COMPOSITE"):
        compositor = subprocess.Popen(["xcompmgr", "-n"])
        time.sleep(.5)
        assert compositor.poll() is None
    app=subprocess.Popen([binary])
    try:
        time.sleep(2)
        win=x('search','--name','^RED-HARD-KISS-LOCKER$').splitlines()[0].decode()
        x('windowfocus',win)
        def unlock():
            time.sleep(.45)
            assert ImageGrab.grab().getpixel((800,610)) == (22,23,29)
            click(370,283)
            type_input(secret)
            x("key","Return")
            time.sleep(.95)
            assert ImageGrab.grab().getpixel((32,183)) == (202,29,62)
        unlock()
        capture('apps.png')
        if compositor:
            assert ImageGrab.grab().getpixel((800,610)) != (22,23,29)
            print("PASS glass active before launcher authentication")
        click(410,315)
        capture('auth.png')
        assert ImageGrab.grab().getpixel((800,610)) == (22,23,29)
        click(485,260)
        click(80,198)
        assert not marker.exists(), "cancel must not launch"
        click(410,315)
        click(340,213);type_input("deliberately wrong")
        click(330,260);time.sleep(.7)
        assert not marker.exists(), "wrong password must not launch"
        click(80,198)
        click(410,315)
        click(340,213);type_input(secret)
        click(330,260);time.sleep(.8)
        assert marker.read_text() == 'called\n'
        print("PASS Xvfb launcher cancel, wrong passphrase, authorized launch")
        click(80,248)
        capture("vault.png")
        click(325,302)
        click(324,185);x("key","ctrl+a");type_input(str(vault))
        click(320,260);type_input(secret)
        click(320,310);time.sleep(1)
        capture("unlocked.png")
        exported = root / 'verified.bin'
        click(525,348)
        click(320,188);type_input(str(exported))
        capture("export.png")
        click(300,270);time.sleep(.7)
        assert exported.read_bytes()==sample.read_bytes()
        print("PASS Xvfb vault authentication, list and byte-identical export")
        # Synchronize on actual writes to a private candidate. Do not guess how
        # long the import takes or capture the contents of the working form.
        large = root / "long-import.bin"
        with large.open("wb") as fixture:
            fixture.truncate(1024**3)
        prior = vault.read_bytes()
        def open_badge():
            status = ImageGrab.grab(bbox=(691,39,819,68)).convert("RGB")
            return any(g > r+40 for (r,g,b) in
                       (status.getpixel((i,j)) for i in range(status.width) for j in range(status.height)))
        assert open_badge(), "missing open status before import"
        sink = None
        try:
            if compositor:
                sink = subprocess.Popen(["xmessage", "-title", "RHK focus sink",
                                         "-geometry", "70x40+1010+700", "Test"])
                other = x("search", "--sync", "--name", "^RHK focus sink$").splitlines()[0].decode()
                x("windowfocus", win)
            click(304,253)
            click(320,188);type_input(str(large))
            x("mousemove",300,270,"click",1)
            deadline = time.monotonic()+6
            while not any(root.glob(".tmp*")):
                assert time.monotonic() < deadline, "import did not reach private staging"
                time.sleep(.01)
            if compositor:
                x("windowfocus", other)
            else:
                click(868,54)
            while any(root.glob(".tmp*")):
                assert time.monotonic() < deadline, "cancelled import did not clean staging"
                time.sleep(.02)
            time.sleep(.5)
            assert vault.read_bytes()==prior, "lock replaced the last known good vault"
            assert not open_badge(), "late unlocked status"
            assert app.poll() is None
            print("PASS slow import cancelled at staging by", "focus loss" if compositor else "Lock now",
                  "with original unchanged and no late unlock")
        finally:
            if sink:
                sink.terminate();sink.wait()
                x("windowfocus", win)
        unlock()
        click(70,298)
        capture("recovery.png")
        click(70,350)
        capture("settings.png")
        click(277,225)
        click(80,248)
        capture("light.png")
        assert not json.loads((profile.parent/'appearance.json').read_text())['dark']
        click(70,350)
        click(277,225)
        click(80,248)
        capture("dark.png")
        assert json.loads((profile.parent/'appearance.json').read_text())['dark']
        print("PASS desktop light and dark theme switching")
        x('windowsize',win,415,490)
        time.sleep(.4)
        ImageGrab.grab(bbox=(0,0,415,490)).save(out/'compact.png')
        click(378,142)
        time.sleep(.4)
        ImageGrab.grab(bbox=(0,0,415,490)).save(out/'compact-panel.png')
        assert all(marker not in profile.read_text() for marker in [key,secret,sample.read_text()])
        print("PASS launcher profile marker scan")

    finally:
        app.terminate();app.wait()
        if compositor:
            compositor.terminate();compositor.wait()
