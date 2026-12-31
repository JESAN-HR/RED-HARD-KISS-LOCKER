"""Xvfb-only launcher setup, new process, incorrect PIN and local owner reset."""
import json
import os
from pathlib import Path
import secrets
import subprocess
import tempfile
import time
from PIL import ImageGrab

assert os.environ.get('RHK_XVFB') == '1'
gui = Path(os.environ.get('RHK_GUI', 'target/release/red-hard-kiss-locker')).resolve(strict=True)
out = Path('.tools')
out.mkdir(exist_ok=True)

def x(*args):
    return subprocess.check_output(['xdotool', *map(str,args)])

def click(a,b):
    x('mousemove',a,b)
    time.sleep(.1)
    x('mousedown',1)
    time.sleep(.15)
    x('mouseup',1)
    time.sleep(.45)

def write(value):
    subprocess.run(['xdotool','type','--delay','25','--file','-'],input=value.encode(),check=True)
    time.sleep(.3)

def pixel(a,b):
    return ImageGrab.grab(bbox=(a,b,a+1,b+1)).getpixel((0,0))

def wait_until(condition):
    deadline=time.monotonic()+12
    while not condition():
        assert time.monotonic()<deadline, 'Timed out waiting for the launcher'
        time.sleep(.15)

def start():
    proc=subprocess.Popen([gui])
    time.sleep(2)
    assert proc.poll() is None
    win=x('search','--onlyvisible','--name','^RED-HARD-KISS-LOCKER$').splitlines()[0].decode()
    x('windowfocus',win)
    time.sleep(.9)
    return proc

def stop(proc):
    proc.terminate()
    proc.wait(timeout=10)

with tempfile.TemporaryDirectory() as tmp:
    root=Path(tmp)
    for key in ('HOME','XDG_CONFIG_HOME','XDG_RUNTIME_DIR','XDG_DATA_HOME','XDG_DATA_DIRS','XDG_CACHE_HOME'):
        os.environ[key]=tmp
    for key in ('DBUS_SESSION_BUS_ADDRESS','WAYLAND_DISPLAY','WAYLAND_SOCKET'):
        os.environ.pop(key,None)
    # Exercise the explicit portfolio handoff without starting a real browser.
    browser=root/'browser'
    browser.write_text('#!/bin/sh\nprintf "%s\\n" "$@" > "$HOME/requested-url"\n')
    browser.chmod(0o700)
    os.environ['BROWSER']=str(browser)
    apps=root/'applications'
    apps.mkdir()
    for name in ['Calculator','Files','Music','Notes','Text Editor','Web Browser']:
        exe=root/name
        exe.write_text('#!/bin/sh\nexit 0\n')
        exe.chmod(0o700)
        (apps/(name+'.desktop')).write_text(
            f'[Desktop Entry]\nName={name}\nType=Application\nExec="{exe}" %U\n')
    profile=root/'red-hard-kiss-locker/launcher.json'
    sentinel=root/'personal.rhk'
    before=secrets.token_bytes(64)
    sentinel.write_bytes(before)
    pin=str(1000+secrets.randbelow(9000))
    admin=secrets.token_hex(9)
    red=(202,29,62)
    ink=(22,23,29)
    app=start()
    try:
        # The only saved screenshots are the empty form and synthetic catalog.
        wait_until(lambda:pixel(32,183)==red)
        x('mousemove',990,676)
        time.sleep(.6)
        ImageGrab.grab(bbox=(0,0,1000,685)).save(out/'installed-apps.png')
        click(340,477)
        write('music')
        click(341,525)
        click(310,305)
        write(pin)
        click(310,368)
        write(pin)
        click(255,404)
        click(315,514)
        write(admin)
        click(315,578)
        write(admin)
        click(320,623)
        wait_until(profile.is_file)
        saved=profile.read_text()
        assert json.loads(saved)['targets']==[str(root/'Music')]
        assert admin not in saved and '"'+pin+'"' not in saved
        print('PASS search, one-click selection, four-digit PIN and separate reset enrollment',flush=True)
        stop(app)
        app=start()
        assert pixel(32,183)==ink
        ImageGrab.grab(bbox=(0,0,1000,685)).save(out/'launcher-locked.png')
        click(75,237)
        assert pixel(32,183)==ink
        click(345,283)
        write('wrong PIN')
        x('key','Return')
        time.sleep(1.1)
        assert pixel(32,183)==ink
        click(345,283)
        write(pin)
        x('key','Return')
        wait_until(lambda:pixel(32,183)==red)
        print('PASS relaunch, locked navigation, incorrect PIN denied and correct PIN accepted',flush=True)
        replacement=str(1000+(int(pin)-1000+1)%9000)
        click(82,333)
        click(339,485)
        click(329,195)
        write(pin)
        click(329,258)
        write(replacement)
        click(329,323)
        write(replacement)
        click(329,370)
        wait_until(lambda:profile.read_text()!=saved)
        changed=profile.read_text()
        for field in ('targets','reset'):
            assert json.loads(changed)[field]==json.loads(saved)[field]
        saved=changed
        stop(app)
        app=start()
        click(345,283)
        write(pin)
        x('key','Return')
        time.sleep(1.1)
        assert pixel(32,183)==ink
        click(345,283)
        write(replacement)
        x('key','Return')
        wait_until(lambda:pixel(32,183)==red)
        print('PASS Settings PIN change, old PIN denied, rules and reset verifier preserved',flush=True)
        click(867,54)
        wait_until(lambda:pixel(32,183)==ink)
        click(345,283)
        write(replacement)
        x('key','Return')
        wait_until(lambda:pixel(32,183)==red)
        click(82,333)
        x('mousemove',540,490)
        x('click','--repeat','10','5')
        time.sleep(.8)
        assert not (root/'requested-url').exists()
        click(379,590)
        wait_until(lambda:(root/'requested-url').is_file())
        assert (root/'requested-url').read_text().splitlines()==['https://jesan-hr.github.io/PORTFOLIO/']
        wait_until(lambda:pixel(32,183)==ink)
        print('PASS Settings locks and requests only the portfolio URL on click',flush=True)
        click(398,383)
        click(341,302)
        write('wrong reset code')
        click(310,335)
        click(352,373)
        time.sleep(1.1)
        assert profile.read_text()==saved and pixel(32,183)==ink
        x('key','Escape')
        time.sleep(.6)
        click(398,383)
        click(341,302)
        write(admin)
        x('key','Return')
        time.sleep(.6)
        assert profile.read_text()==saved and pixel(32,183)==ink
        click(310,335)
        click(352,373)
        wait_until(lambda:not profile.exists())
        wait_until(lambda:pixel(32,183)==red)
        assert sentinel.read_bytes()==before
        stop(app)
        app=start()
        assert not profile.exists() and pixel(32,183)==red
        print('PASS reset requires both code and consent, first-run restored, vault marker unchanged')
    finally:
        stop(app)
