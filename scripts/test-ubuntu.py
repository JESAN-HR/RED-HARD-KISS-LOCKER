"""Full Ubuntu Server serial login comparison. Run only against the signed disposable cloud image."""
from pathlib import Path
import base64, hashlib, os, secrets, subprocess, tempfile
import pexpect, time
root = Path.cwd()
base = root / ".tools/vm/usr"
image = root / ".tools/noble/noble-server-cloudimg-amd64.img"
subprocess.run(["gpgv","--keyring","/usr/share/keyrings/ubuntu-cloudimage-keyring.gpg",
                "SHA256SUMS.gpg","SHA256SUMS"],cwd=image.parent, check=True)
with image.open("rb") as src:
    digest = hashlib.file_digest(src, "sha256").hexdigest()
assert digest + " *" + image.name in (image.parent/"SHA256SUMS").read_text().splitlines()
with tempfile.TemporaryDirectory() as tmp:
    work = Path(tmp)
    seed = work/"seed"
    seed.mkdir()
    (seed/"meta-data").write_text("instance-id: rhk-lab\nlocal-hostname: rhklab\n")
    (seed/"network-config").write_text('version: 2\nethernets: {}\n')
    password = secrets.token_hex(14)
    hashed = subprocess.check_output(["openssl","passwd","-6","-stdin"],input=password.encode()).decode().strip()
    data = """#cloud-config
users:
  - name: labowner
    uid: 20000
    shell: /bin/bash
    sudo: ALL=(ALL) NOPASSWD:ALL
    lock_passwd: false
    passwd: HASH
  - name: rhkguest
    uid: 20001
    shell: /bin/bash
    lock_passwd: false
    passwd: HASH
write_files:
""".replace("HASH",hashed)
    for src, dest in [("platform/linux/rhk-policy","/opt/lab/policy"),("/usr/bin/getfacl","/usr/bin/getfacl"),("/usr/bin/setfacl","/usr/bin/setfacl")]:
        data+=f"  - path: {dest}\n    permissions: '0755'\n    encoding: b64\n    content: {base64.b64encode(Path(src).read_bytes()).decode()}\n"
    data+="""runcmd:
  - mkdir -p /opt/rhk-demo
  - cp /usr/bin/true /opt/rhk-demo/sample
  - chmod 755 /opt /opt/rhk-demo /opt/rhk-demo/sample
  - echo RHK_READY >/dev/ttyS0
"""
    (seed/"user-data").write_text(data)
    disk = work/"seed.iso"
    subprocess.run(["xorriso","-as","mkisofs","-quiet","-volid","cidata","-joliet","-rock","-o",disk,seed],check=True)
    os.environ["LD_LIBRARY_PATH"]=str(base/"lib/x86_64-linux-gnu")
    os.environ["TMPDIR"]=str(work)
    args=["-accel","tcg","-cpu","max","-m","1024","-smp","1","-nodefaults","-display","none","-serial","stdio",
          "-nic","none","-no-reboot","-L",str(base/"share/qemu"),"-bios",str(base/"share/seabios/bios-256k.bin"),
          "-drive",f"file={image},format=qcow2,if=virtio,snapshot=on","-drive",f"file={disk},format=raw,media=cdrom,readonly=on"]
    vm=pexpect.spawn(str(base/"bin/qemu-system-x86_64"),args,timeout=1200,encoding='utf8',codec_errors='ignore')
    try:
        milestones=["RHK_READY", "Linux version ", "Reached target", "Starting cloud-init", "Cloud-init v.", "Failed to start", "login: ", "Kernel panic", "No bootable device", "Booting from Hard Disk", "Ubuntu 24.04", "Welcome to"]
        deadline=time.monotonic()+1200
        while True:
            seen=vm.expect_exact(milestones,timeout=max(1,deadline-time.monotonic()))
            if seen==0: break
            print("Boot stage",milestones[seen],flush=True)
            if seen in (7,8): raise SystemExit(1)
        print("PASS signed Ubuntu guest booted without host mounts or network",flush=True)
        def login(user):
            print("Console login",user,flush=True)
            if user=="labowner" and not getattr(login,"started",False):
                vm.sendline("")
                vm.expect("login: ",timeout=120)
                login.started=True
            vm.sendline(user)
            vm.expect("Password:",timeout=60)
            vm.sendline(password)
            vm.expect(r"\$ ",timeout=90)
            vm.sendline("stty -echo; export TERM=dumb; PS1=LAB\\>\\ ")
            vm.expect_exact("LAB> ",timeout=30)
        def run(command, expected=0):
            print("Guest command",command,flush=True)
            vm.sendline(command+"; echo __STATUS__$?")
            vm.expect(r"__STATUS__(\d+)",timeout=60)
            status=int(vm.match.group(1))
            result=vm.before.replace("\r","").strip()
            print(result,"exit",status,flush=True)
            assert status==expected,(status,expected)
            vm.expect_exact("LAB> ",timeout=30)
        def logout():
            vm.sendline("exit")
            vm.expect("login: ",timeout=60)
        target="/opt/rhk-demo/sample"
        identity="id; grep -E '^(Uid|Gid|Groups|CapEff):' /proc/self/status; stat -c '%d:%i %u:%g %a' "+target
        login("labowner")
        run("grep PRETTY_NAME /etc/os-release; uname -r; "+identity)
        run("sudo /opt/lab/policy preview")
        run("sudo /opt/lab/policy apply --owner-approved")
        run("getfacl -cn "+target)
        run(target)
        switch="sudo setpriv --reuid=20001 --regid=20001 --clear-groups "
        run(switch+"sh -c \"id; grep CapEff /proc/self/status\"")
        run(switch+target,126)
        run(switch+"sh -c 'exec "+target+"'",126)
        logout()
        login("rhkguest")
        run(identity)
        run(target,126)
        run("/usr/bin/true")
        run("/opt/lab/policy rollback --owner-approved",3)
        logout()
        login("labowner")
        run("sudo rm /opt/lab/policy && test ! -e /opt/lab/policy")
        run(switch+target,126)
        run("sudo setfacl -b "+target+" && getfacl -cn "+target)
        run(switch+target)
        logout()
        login("rhkguest")
        run(identity)
        run(target)
        print("PASS guest and owner console logins, matching direct/child denial, removal and independent rollback")
    except (pexpect.EOF,pexpect.TIMEOUT):
        # Never log login input, cloud-init secrets or unfiltered boot messages.
        for line in vm.before.splitlines():
            if "qemu-system-x86_64:" in line: print(line[:300])
        print("Guest did not reach the next expected console state",flush=True)
        raise SystemExit(1) from None
    finally:
        vm.close(force=True)
