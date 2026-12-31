"""Exercise the installed password dialog with a temporary, private socket pair."""
from pathlib import Path
import os
import socket
import struct
import subprocess
import tempfile
import time
from PIL import ImageGrab

assert os.environ['RHK_XVFB']=='1' and os.getuid()==0
assert Path('/proc/self/uid_map').read_text().split()[2]=='1'
gui=Path((Path(os.environ['RHK_RELEASE_WORK'])/'last-pkg').read_text().strip())/'usr/bin/red-hard-kiss-locker'

def x(*args):
    return subprocess.check_output(['xdotool',*args])

with tempfile.TemporaryDirectory() as tmp:
    for key in ('HOME','XDG_RUNTIME_DIR','XDG_CONFIG_HOME','XDG_DATA_HOME','XDG_DATA_DIRS','XDG_CACHE_HOME'):
        os.environ[key]=tmp
    for key in ('DBUS_SESSION_BUS_ADDRESS','WAYLAND_DISPLAY','WAYLAND_SOCKET'):
        os.environ.pop(key,None)
    for cancel in [True,False]:
        a,b=socket.socketpair()
        a.settimeout(10)
        proc=subprocess.Popen([gui,'--authorize'],stdin=b)
        b.close()
        try:
            a.sendall(struct.pack('<I',7)+b'firefox')
            time.sleep(3)
            w=x('search','--name','^KISS App Lock$').splitlines()[0].decode()
            x('windowfocus',w)
            time.sleep(.6)
            if cancel:
                x('mousemove','900','670')
                rect=x('getwindowgeometry','--shell',w).decode().splitlines()
                d=dict(l.split('=',1) for l in rect)
                left,top=int(d['X']),int(d['Y'])
                ImageGrab.grab(bbox=(left,top,left+int(d['WIDTH']),top+int(d['HEIGHT']))).save('.tools/app-lock/prompt.png')
                x('key','Escape')
                assert not a.recv(1)
            else:
                for attempt in (b'wrong',b'test-only'):
                    x('type',attempt.decode())
                    x('key','Return')
                    n,=struct.unpack('<I',a.recv(4,socket.MSG_WAITALL))
                    assert a.recv(n,socket.MSG_WAITALL)==attempt
                    a.sendall(b'0' if attempt==b'wrong' else b'1')
                    time.sleep(.8)
            assert proc.wait(timeout=8)==0
        finally:
            proc.terminate()
            proc.wait()
            a.close()
print("PASS packaged KISS password prompt, cancel, retry, single-use response and exit")
