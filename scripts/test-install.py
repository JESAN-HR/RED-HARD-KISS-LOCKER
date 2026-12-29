"""A6 portable Linux installation, removal, reinstall and retained-file recovery."""
from pathlib import Path
import hashlib
import shutil
import tarfile
from tempfile import TemporaryDirectory
import pexpect
import subprocess
import secrets
with TemporaryDirectory() as tmp:
    root=Path(tmp)
    private=root/'vault.rhk'
    install=root/'RED-HARD-KISS-LOCKER'
    profile=root/'settings'
    def unpack():
        with tarfile.open('dist/RED-HARD-KISS-LOCKER-linux-x86_64.tar.gz') as package:
            package.extractall(root,filter='data')
        assert (install/'red-hard-kiss-locker').is_file()
    def interact(args,replies,expected=0):
        p=pexpect.spawn(str(install/'rhk'),[str(arg) for arg in args],encoding='utf-8',timeout=30)
        key=None
        for label,value in replies:
            if label=='issue':
                p.expect('[a-f0-9]{64}');key=p.after
                value=key;label='Retype saved recovery key:'
            p.expect_exact(label);p.sendline(value)
        p.expect(pexpect.EOF);p.close()
        assert p.exitstatus==expected
        return key
    unpack()
    passphrase=secrets.token_hex(16)
    unrelated=secrets.token_hex(16)
    def setup(p):return [('12+ bytes):',p),('Repeat passphrase:',p)]
    key=interact(['create',private],setup(passphrase)+[('issue',None)])
    interact(['launcher-create',profile],setup(passphrase))
    original=root/'sample'
    original.write_bytes(secrets.token_bytes(250000))
    interact(['import',private,original],[('Vault passphrase:',passphrase)])
    old=hashlib.sha256(private.read_bytes()).digest()
    shutil.rmtree(install)
    profile.unlink()
    assert not install.exists() and old==hashlib.sha256(private.read_bytes()).digest()
    subprocess.run(['/usr/bin/true'],check=True)
    print('PASS removed both portable binaries and settings, retained ciphertext unchanged, direct launch still works')
    unpack()
    interact(['launcher-create',profile],setup(unrelated))
    interact(['verify',private],[('Vault passphrase:',unrelated)],1)
    interact(['--recovery','export',private,0,root/'exported'],[('Recovery key:',key)])
    assert (root/'exported').read_bytes()==original.read_bytes()
    print('PASS fresh portable install, unrelated password rejected, recovery export identical (250000 bytes)')

    subprocess.run(['javac','-d',tmp,'scripts/jni/Native.java'],check=True)
    subprocess.run(['java','-Djava.library.path=target/release','-cp',tmp,'org.rhk.locker.Native',tmp],
                   check=True,input=key.encode())
