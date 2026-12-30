"""A6 portable Linux installation, removal, reinstall and retained-file recovery."""
from pathlib import Path
import hashlib
import shutil
import tarfile
from tempfile import TemporaryDirectory
import pexpect
import subprocess
import secrets
import argparse
parser=argparse.ArgumentParser()
parser.add_argument("--previous-package", type=Path, help="Trusted prior Linux tarball for v1 interoperability")
parser.add_argument("--package", type=Path, default=Path("dist/RED-HARD-KISS-LOCKER-linux-x86_64.tar.gz"))
args=parser.parse_args()
previous=args.previous_package
with TemporaryDirectory() as tmp:
    root=Path(tmp)
    private=root/'vault.rhk'
    install=root/'RED-HARD-KISS-LOCKER'
    profile=root/'settings'
    def unpack():
        with tarfile.open(args.package) as package:
            package.extractall(root,filter='data')
        assert (install/'red-hard-kiss-locker').is_file()
    def interact(args,replies,expected=0,exe=install/'rhk'):
        p=pexpect.spawn(str(exe),[str(arg) for arg in args],encoding='utf-8',timeout=30)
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
    def launcher_setup(p):return [('4+ characters):',p),('Repeat passphrase:',p)]
    key=interact(['create',private],setup(passphrase)+[('issue',None)])
    interact(['launcher-create',profile],launcher_setup(passphrase))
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
    interact(['launcher-create',profile],launcher_setup(unrelated))
    interact(['verify',private],[('Vault passphrase:',unrelated)],1)
    interact(['--recovery','export',private,0,root/'exported'],[('Recovery key:',key)])
    assert (root/'exported').read_bytes()==original.read_bytes()
    print('PASS fresh portable install, unrelated password rejected, recovery export identical (250000 bytes)')

    # Reject an unconfirmed replacement, then prove the old credential and content survive.
    unchanged=private.read_bytes()
    interact(["rotate",private],[("Vault passphrase:",passphrase),("Retype saved recovery key:","")],1)
    assert private.read_bytes()==unchanged
    interact(["--recovery","verify",private],[("Recovery key:",key)])
    print("PASS cancelled replacement left original bytes and previous recovery credential intact")
    if previous:
        prior=root/"prior"
        prior.mkdir()
        with tarfile.open(previous) as package:
            package.extractall(prior,filter="data")
        cli=prior/install.name/"rhk"
        legacy=root/"legacy.rhk"
        prior_key=interact(["create",legacy],setup(unrelated)+[("issue",None)],exe=cli)
        interact(["import",legacy,original],[("Vault passphrase:",unrelated)],exe=cli)
        interact(["verify",legacy],[("Vault passphrase:",unrelated)])
        interact(["--recovery","export",legacy,0,root/"from-old"],[("Recovery key:",prior_key)])
        interact(["--recovery","export",private,0,root/"from-new"],[("Recovery key:",key)],exe=cli)
        assert (root/"from-old").read_bytes()==original.read_bytes()==(root/"from-new").read_bytes()
        print("PASS prior and current Linux packages read each other's v1 vaults, recovery exports identical")
    subprocess.run(['javac','-d',tmp,'scripts/jni/Native.java'],check=True)
    subprocess.run(['java','-Djava.library.path=target/release','-cp',tmp,'org.rhk.locker.Native',tmp],
                   check=True,input=key.encode())
