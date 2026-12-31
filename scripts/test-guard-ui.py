"""Exercise the DEB system-lock button in a disposable mount namespace with a rejecting pkexec stand-in."""
import os
import subprocess
import tempfile
import time
from pathlib import Path
from PIL import ImageGrab
assert os.environ['RHK_XVFB']=='1'
base=Path('.tools/app-lock').resolve()
base.mkdir(exist_ok=True,parents=True)
lab=Path((Path(os.environ['RHK_RELEASE_WORK'])/'last-pkg').read_text().strip())
with tempfile.TemporaryDirectory() as tmp:
    home=Path(tmp)
    env=os.environ.copy()
    for k in ('HOME','XDG_RUNTIME_DIR','XDG_CONFIG_HOME','XDG_DATA_HOME','XDG_DATA_DIRS','XDG_CACHE_HOME'):
        env[k]=tmp
    for k in ('WAYLAND_DISPLAY','WAYLAND_SOCKET','DBUS_SESSION_BUS_ADDRESS'):
        env.pop(k,None)
    fake=home/'cancel'
    profile=home/'red-hard-kiss-locker/launcher.json'
    profile.parent.mkdir()
    import json
    data=json.loads(subprocess.check_output(['target/release/examples/guest','fixture']))
    data["targets"]=["/snap/bin/firefox","/usr/bin/gnome-calculator"]
    profile.write_text(json.dumps(data))
    fake.write_text("""#!/bin/sh
[ "$1 $2 $3" = "--disable-internal-agent /usr/lib/red-hard-kiss-locker/rhk-guard apply" ] || exit 1
IFS= read -r input || :
printf %s "$input" >"$HOME/request"
exit 1
""")
    fake.chmod(0o700)
    args=['bwrap',
          '--die-with-parent',
          '--unshare-user',
          '--unshare-net',
          '--ro-bind','/','/',
          '--dev','/dev',
          '--proc','/proc',
          '--tmpfs','/run',
          '--tmpfs','/opt',
          '--bind',tmp,tmp,
          '--tmpfs','/usr/lib',
          '--ro-bind','/usr/lib/x86_64-linux-gnu','/usr/lib/x86_64-linux-gnu',
          '--ro-bind',str(lab/'usr/lib/red-hard-kiss-locker'),'/usr/lib/red-hard-kiss-locker',
          '--ro-bind',str(fake),'/usr/bin/pkexec',str(lab/'usr/bin/red-hard-kiss-locker')]
    p=subprocess.Popen(args,env=env)
    try:
        time.sleep(3)
        assert p.poll() is None
        def x(*args):
            return subprocess.check_output(['xdotool',*args])
        w=x('search',
          '--name','^RED-HARD-KISS-LOCKER$').splitlines()[0].decode()
        x('windowfocus',w)
        time.sleep(.6)
        x('type','guest-kiss-only')
        x('key','Return')
        time.sleep(1.5)
        x('mousemove','988','674')
        time.sleep(1)
        img=ImageGrab.grab(bbox=(0,0,1000,685))
        img.save(base/'system-lock.png')
        x1,y1=next((i,j) for j in range(140,360) for i in range(268,390) if img.getpixel((i,j))==(202,29,62))
        x('mousemove',str(x1+27),str(y1+14))
        time.sleep(.5)
        x('mousedown','1')
        time.sleep(.35)
        x('mouseup','1')
        time.sleep(1.5)
        assert json.loads((home/'request').read_text())['targets']==data['targets']
        assert p.poll() is None
        print("PASS packaged UI requested the guard with both selected apps, simulated cancellation left app running")
    finally:
        p.terminate()
        p.wait()
