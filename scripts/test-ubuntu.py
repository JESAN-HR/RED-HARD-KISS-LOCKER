"""Signed Ubuntu Server guest, normal serial PAM logins, ephemeral local ACL fixture."""
import hashlib
import json
import os
from pathlib import Path
import re
import secrets
import subprocess
import tempfile
import time

import pexpect

root = Path.cwd()
base = root / ".tools/vm/usr"
image = root / ".tools/noble/noble-server-cloudimg-amd64.img"
env = dict(os.environ, LD_LIBRARY_PATH=str(base / "lib/x86_64-linux-gnu"))


def check(condition, message):
    if not condition:
        raise RuntimeError(message)


def prepare(work):
    subprocess.run(["gpgv", "--keyring", "/usr/share/keyrings/ubuntu-cloudimage-keyring.gpg",
                    "SHA256SUMS.gpg", "SHA256SUMS"], cwd=image.parent, check=True)
    with image.open("rb") as src:
        digest = hashlib.file_digest(src, "sha256").hexdigest()
    check(digest + " *" + image.name in (image.parent / "SHA256SUMS").read_text().splitlines(),
          "Image does not match signed checksums")
    print("PASS signed Ubuntu image", digest[:16])
    # No loop devices, guest mounts, host account edits or in-place changes to the image.
    subprocess.run([base / "bin/qemu-img", "convert", "-f", "qcow2", "-O", "raw", image, "disk"],
                   env=env, cwd=work, check=True)
    table = json.loads(subprocess.check_output(["sfdisk", "--json", "disk"], cwd=work))["partitiontable"]
    size = table["sectorsize"]
    for part, label in [(1, "root"), (16, "boot")]:
        spec = next(t for t in table["partitions"] if Path(t["node"]).name == f"disk{part}")
        subprocess.run(["dd", "if=disk", "of="+label, "bs=1M", "iflag=skip_bytes,count_bytes",
                        f"skip={spec['start']*size}", f"count={spec['size']*size}",
                        "conv=sparse", "status=none"], cwd=work, check=True)

    def fs(command, disk="root"):
        result = subprocess.run(["debugfs", "-w", "-R", command, disk], cwd=work,
                                check=True, text=True, capture_output=True)
        check(len(result.stderr.splitlines()) <= 1, "Guest filesystem preparation failed: "+result.stderr)
        return result.stdout

    files = fs("ls -l /", "boot")
    for prefix, local in (("vmlinuz-", "kernel"), ("initrd.img-", "initrd")):
        name = next(row.split()[-1] for row in files.splitlines() if row.split() and row.split()[-1].startswith(prefix))
        check(re.fullmatch(r"[a-z0-9.-]+", name), "Unexpected guest boot file")
        fs(f"dump /{name} {local}", "boot")
    password = secrets.token_hex(14)
    digest = subprocess.check_output(["openssl", "passwd", "-6", "-stdin"],
                                     input=password.encode()).decode().strip()
    # Keep the stock Ubuntu kernel, initrd, systemd, agetty, login, PAM and user shells.
    # A narrow systemd target skips network/cloud provisioning on this offline guest.
    # ttyS0 already exists in the devtmpfs mounted by the signed initrd.
    # TCG may miss the udev unit's 90 s deadline. Preserve Ubuntu's actual
    # agetty command and PAM login, ordering the getty after our fixture.
    getty = fs("cat /usr/lib/systemd/system/serial-getty@.service")
    service = getty.split("[Service]", 1)[1].split("[Install]", 1)[0]
    check("/sbin/agetty" in service, "No Ubuntu getty")
    (work / "login").write_text("""[Unit]
Description=Ubuntu serial login on ttyS0
DefaultDependencies=no
Requires=rhk-fixture.service
After=rhk-fixture.service
[Service]""" + service.replace("%I", "ttyS0").replace("%i", "ttyS0"))
    (work / "target").write_text("""[Unit]
Description=Offline console lab
DefaultDependencies=no
Requires=rhk-fixture.service rhk-login.service
After=rhk-fixture.service
""")
    (work / "unit").write_text("""[Unit]
Description=One-time synthetic accounts and fixture
DefaultDependencies=no
Before=rhk-login.service
[Service]
Type=oneshot
TimeoutStartSec=300
ExecStart=/bin/sh /rhk-prepare
RemainAfterExit=yes
StandardOutput=tty
StandardError=tty
TTYPath=/dev/ttyS0
""")
    (work / "prepare").write_text("""set -eu
test -c /dev/ttyS0
mkdir -p /run/lock /run/user /var/log /etc/sudoers.d
echo '127.0.1.1 rhklab' >>/etc/hosts
hostname rhklab
for pair in labowner:20000 rhkguest:20001; do
    name=${pair%:*}
    n=${pair#*:}
    groupadd -g "$n" "$name"
    useradd -m -u "$n" -g "$n" -s /bin/bash "$name"
    echo "$name:HASH" | chpasswd -e
done
printf '%s\\n' 'labowner ALL=(ALL) NOPASSWD:ALL' >/etc/sudoers.d/rhk-lab
chmod 440 /etc/sudoers.d/rhk-lab
mkdir -p /opt/rhk-demo /opt/lab
install -m 755 /rhk-policy /opt/lab/policy
install -m 755 /rhk-getfacl /usr/bin/getfacl
install -m 755 /rhk-setfacl /usr/bin/setfacl
install -m 755 /usr/bin/true /opt/rhk-demo/sample
chmod 755 /opt /opt/rhk-demo
echo RHK_READY
""".replace('"$name:HASH"', '"$name:"\'' + digest + "'"))
    for local, dest in (("target", "/etc/systemd/system/rhk.target"),
                        ("unit", "/etc/systemd/system/rhk-fixture.service"),
                        ("login", "/etc/systemd/system/rhk-login.service"),
                        ("prepare", "/rhk-prepare")):
        fs(f"write {local} {dest}")
    for source, label in [(root / "platform/linux/rhk-policy", "policy"),
                          (Path("/usr/bin/getfacl"), "getfacl"), (Path("/usr/bin/setfacl"), "setfacl")]:
        (work / label).write_bytes(source.read_bytes())
        fs(f"write {label} /rhk-{label}")
    fs("set_inode_field /rhk-prepare mode 0100600")
    if os.environ.get("RHK_GUEST_PACKAGE"):
        package = Path(os.environ["RHK_GUEST_PACKAGE"])
        for exe in ("rhk", "red-hard-kiss-locker"):
            (work/exe).write_bytes((package/exe).read_bytes())
            fs(f"write {exe} /opt/{exe}")
            fs(f"set_inode_field /opt/{exe} mode 0100755")
    if os.environ.get("RHK_GUEST_GUARD"):
        for source, dest in [
            (Path(os.environ["RHK_GUEST_GUARD"]), "/rhk-guard"),
            (root/"scripts/brave-guest-agent.py", "/rhk-session-agent.py"),
            (root/"scripts/release/rhk-brave@.service", "/etc/systemd/system/rhk-brave@.service"),
            (root/"scripts/release/org.rhk.locker.policy", "/usr/share/polkit-1/actions/org.rhk.locker.policy")
        ]:
            local=work/Path(dest).name
            local.write_bytes(source.read_bytes())
            fs(f"write {local.name} {dest}")
        (work/"login").write_text((work/"login").read_text().replace("After=rhk-fixture.service",
            "Wants=dbus.service systemd-logind.service polkit.service systemd-user-sessions.service\n"
            "After=rhk-fixture.service dbus.service systemd-logind.service polkit.service systemd-user-sessions.service"))
        (work/"prepare").write_text((work/"prepare").read_text().replace("echo RHK_READY","""mkdir -p /usr/lib/red-hard-kiss-locker /opt/brave.com/brave
install -m755 /rhk-guard /usr/lib/red-hard-kiss-locker/rhk-brave-guard
install -m755 /usr/bin/true /opt/brave.com/brave/brave
ln -s /opt/brave.com/brave/brave /usr/bin/brave
echo RHK_READY"""))
        for local,dest in [("prepare","/rhk-prepare"),("login","/etc/systemd/system/rhk-login.service")]:
            fs(f"rm {dest}")
            fs(f"write {local} {dest}")
    return password


def trial(vm, password):
    deadline = time.monotonic()+900
    stages = ["RHK_READY", "Linux version ", "Welcome to", "Started Serial Getty",
              "Failed to start", "Kernel panic", "ALERT!", "Reached target", "initramfs)"]
    while True:
        seen = vm.expect_exact(stages, timeout=max(1, deadline-time.monotonic()))
        if seen == 0:
            break
        line = vm.readline().strip()
        if seen in (1, 2, 3, 4, 7):
            print("Boot stage", stages[seen], re.sub(r"\x1b\[[0-9;]*m", "", line)[:100])
        check(seen not in (5, 6, 8), "Ubuntu boot failed")
    print("PASS guest fixture prepared, no host mounts or network")

    def login(user):
        print("Console login", user)
        if os.environ.get("RHK_GUEST_GUARD"):
            cut=time.monotonic()+540
            while True:
                notice=vm.expect_exact(["login: ", "Failed to start", "Reached target", "Starting ", "Dependency failed", "Timed out"],timeout=max(1,cut-time.monotonic()))
                if not notice:
                    break
                print("Guest startup", notice, re.sub(r"\x1b\[[0-9;]*m","",vm.readline().strip())[:110])
        else:
            vm.expect_exact("login: ", timeout=180)
        print("Serial login prompt received")
        vm.sendline(user)
        vm.expect_exact("Password:", timeout=120)
        print("Password challenge received")
        vm.sendline(password)
        vm.expect_exact("$ ", timeout=240)
        print("Authenticated shell received")
        vm.sendline("stty -echo; export TERM=dumb; PS1='LAB''> '")
        vm.expect_exact("LAB> ", timeout=90)

    def run(command, expected=0, timeout=120):
        print("Guest command", command)
        vm.sendline(command+"; echo __STATUS__$?")
        vm.expect(r"__STATUS__(\d+)", timeout=timeout)
        status = int(vm.match.group(1))
        result = vm.before.replace("\r", "").strip()
        print(result, "exit", status)
        vm.expect_exact("LAB> ", timeout=90)
        if expected is None:
            check(status in (0, 126), "Unexpected dispatcher status")
            return status
        check(status == expected, f"Observed {status}, expected {expected}")
        return result

    target = "/opt/rhk-demo/sample"
    identity = "id; grep -E '^(Uid|Gid|Groups|CapEff|CapBnd):' /proc/self/status; stat -c '%d:%i %u:%g %a' "+target
    login("labowner")
    run("grep PRETTY_NAME /etc/os-release; uname -r; setpriv --version; "+identity)
    if os.environ.get("RHK_GUEST_PACKAGE"):
        package = Path(os.environ["RHK_GUEST_PACKAGE"])
        hashes = run("getconf GNU_LIBC_VERSION; sha256sum /opt/rhk /opt/red-hard-kiss-locker")
        for exe in ("rhk", "red-hard-kiss-locker"):
            check(hashlib.sha256((package/exe).read_bytes()).hexdigest() in hashes, "Guest executable mismatch")
        dependencies = run("ldd -r /opt/red-hard-kiss-locker")
        check("not found" not in dependencies and "undefined symbol" not in dependencies, "GUI dependencies")
        check("Export matches byte for byte" in run("/opt/rhk demo", timeout=650), "CLI demo failed")
        print("PASS signed guest CLI demo and GUI loader check")
    if os.environ.get("RHK_GUEST_GUARD"):
        run("systemctl is-active dbus polkit systemd-logind")
        run("pkaction --action-id org.rhk.locker.open-brave --verbose")
        run("brave")
        run("sudo systemctl enable --now rhk-brave@20000.service", timeout=240)
        run("sleep 3; systemctl is-active rhk-brave@20000.service; cat /run/rhk-brave-20000/marked")
        run("loginctl list-sessions --no-legend --no-pager; id; cat /proc/$$/sessionid")
        # A pkttyagent registered only for the shell does not cover a child exec.
        # Register Polkit's stock text listener for the session, like a desktop agent.
        run("ln -s /usr/bin/brave /tmp/browser-shortcut")
        vm.sendline("set +m; python3 /rhk-session-agent.py </dev/tty >/dev/tty 2>&1 & agent=$!")
        vm.expect_exact("SESSION_AGENT_READY", timeout=90)
        run("kill -0 $agent")
        for command, accept in (("brave", True), ("/opt/brave.com/brave/brave", False),
                                ("/tmp/browser-shortcut", True)):
            vm.sendline(command+"; echo __STATUS__$?")
            outcome=vm.expect([r"Password:", r"__STATUS__(\d+)"], timeout=100)
            if outcome:
                print(vm.before[-600:])
                run("sudo journalctl --no-pager -n 25 -u rhk-brave@20000.service -u polkit.service")
                raise RuntimeError("No system password challenge")
            vm.sendline(password if accept else secrets.token_hex(14))
            index=vm.expect([r"__STATUS__(\d+)", r"Password:"],timeout=90)
            while index:
                check(not accept, "Valid password rejected")
                vm.sendline(secrets.token_hex(14))
                index=vm.expect([r"__STATUS__(\d+)", r"Password:"],timeout=90)
            status=int(vm.match.group(1))
            vm.expect_exact("LAB> ",timeout=90)
            check(status==(0 if accept else 126),f"unexpected browser exit {status}")
            print("PASS real Polkit password", "accepted" if accept else "rejected")
        run("kill $agent; sudo systemctl disable --now rhk-brave@20000.service", timeout=240)
        run("brave")
        print("PASS native Ubuntu guard and rollback with disposable executable")
        return
    run("sudo /opt/lab/policy preview")
    baseline = run("getfacl -cn "+target)
    run("sudo /opt/lab/policy apply --owner-approved")
    run("getfacl -cn "+target)
    run(target)
    # A root dispatcher can retain capabilities at the initial exec check.
    # Remove only DAC_OVERRIDE *before* starting it, then compare the same UID,
    # GID, supplementary group, path, inode and unmodified ACL.
    drop = "sudo setpriv --bounding-set=-dac_override "
    options = "setpriv --reuid=20001 --regid=20001 --groups=20001 "
    switch = "sudo " + options
    run("sudo grep -E '^(CapEff|CapBnd):' /proc/self/status")
    run(drop+"grep -E '^(CapEff|CapBnd):' /proc/self/status")
    first = run("sudo setpriv --reuid=20001 --regid=20001 --clear-groups "+target, None)
    grouped = run(switch+target, None)
    print("Observed privileged dispatcher exit codes", first, grouped)
    run(drop+options+target, 126)
    run(switch+'sh -c "' + identity + '"')
    run(switch+"sh -c 'exec "+target+"'", 126)
    run("getfacl -cn "+target)
    vm.sendline("exit")
    login("rhkguest")
    run(identity)
    run(target, 126)
    run("/usr/bin/true")
    run("/opt/lab/policy rollback --owner-approved", 3)
    vm.sendline("exit")
    login("labowner")
    run("sudo rm /opt/lab/policy && test ! -e /opt/lab/policy")
    run(drop+options+target, 126)
    run(switch+"sh -c 'exec "+target+"'", 126)
    run("sudo setfacl -b "+target)
    check(run("getfacl -cn "+target) == baseline, "ACL mismatch after independent rollback")
    run(drop+options+target)
    vm.sendline("exit")
    login("rhkguest")
    run(identity)
    run(target)
    print("PASS guest and owner console logins, capability-restricted and shell denial, removal and independent rollback")


with tempfile.TemporaryDirectory(dir=root / ".tools") as tmp:
    work = Path(tmp)
    password = prepare(work)
    args = ["-accel", "tcg", "-cpu", "max", "-m", "1024", "-smp", "1", "-nodefaults",
            "-display", "none", "-serial", "stdio", "-nic", "none", "-no-reboot",
            "-L", str(base/"share/qemu"), "-bios", str(base/"share/seabios/bios-256k.bin"),
            "-drive", "file=root,format=raw,if=virtio", "-kernel", "kernel", "-initrd", "initrd",
            "-append", "root=/dev/vda rw console=ttyS0 fstab=no cloud-init=disabled systemd.unit=rhk.target "
                       "systemd.show_status=yes systemd.mask=systemd-networkd-wait-online.service"]
    if os.environ.get("RHK_GUEST_GUARD"):
        # No hotplug or network devices are required for the serial-only trial.
        args[-1]+=" systemd.mask=systemd-udev-trigger.service systemd.mask=systemd-networkd.service"
    vm = pexpect.spawn(str(base/"bin/qemu-system-x86_64"), args, cwd=tmp, env=env,
                       timeout=120, encoding="utf8", codec_errors="ignore")
    try:
        trial(vm, password)
    except (pexpect.EOF, pexpect.TIMEOUT):
        raise SystemExit("Guest did not reach the next expected console state") from None
    finally:
        vm.close(force=True)
