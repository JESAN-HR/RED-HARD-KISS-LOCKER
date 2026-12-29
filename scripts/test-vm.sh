#!/usr/bin/env bash
# New ephemeral initramfs. No host volumes, accounts, disks, network or KVM.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
base="$PWD/.tools/vm"
export LD_LIBRARY_PATH="$base/usr/lib/x86_64-linux-gnu"
qemu=${QEMU:-"$base/usr/bin/qemu-system-x86_64"}
kernel=${KERNEL:-"$base/boot/vmlinuz-7.0.0-14-generic"}
share=${VM_SHARE:-"$base/usr/share"}
root="$work/root"
mkdir -p "$root"/{proc,sys,dev,etc,bin,usr/bin,opt,tmp}
cp /usr/bin/busybox "$root/bin/"
ln -s busybox "$root/bin/sh"
cp -L /usr/bin/true "$root/bin/fixture"
for exe in /usr/bin/{getfacl,setfacl,setpriv} /usr/bin/true; do
    cp -L "$exe" "$root/usr/bin/"
    ldd "$exe" | awk '{for(i=1;i<=NF;i++)if($i~/^\//)print $i}' | while read -r lib; do
        cp --parents -L "$lib" "$root"
    done
done
printf 'root:x:0:0:root:/:/bin/sh\nrhkguest:x:20001:20001:fixture:/:/bin/sh\n' >"$root/etc/passwd"
printf 'root:x:0:\nrhkguest:x:20001:\n' >"$root/etc/group"
cp platform/linux/rhk-policy "$root/policy"
cp platform/linux/vm-init "$root/init"
(cd "$root"; find . -print0 | cpio --null -o --format=newc --owner=0:0 --quiet | gzip -1 > "$work/init.gz")
timeout 100 "$qemu" -accel tcg -cpu max -m 512 -nodefaults -no-reboot -display none -serial stdio -nic none \
    -L "$share/qemu" -bios "$share/seabios/bios-256k.bin" -kernel "$kernel" -initrd "$work/init.gz" \
    -append 'console=ttyS0 quiet panic=1 rdinit=/init' | tee "$work/out"
grep -q RHK_VM_SUCCESS "$work/out"
