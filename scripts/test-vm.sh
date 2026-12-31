#!/usr/bin/env bash
# New ephemeral initramfs. No host volumes, accounts, disks, network or KVM.
set -euo pipefail
umask 022
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
base="$PWD/.tools/vm"
export LD_LIBRARY_PATH="$base/usr/lib/x86_64-linux-gnu"
qemu=${QEMU:-"$base/usr/bin/qemu-system-x86_64"}
kernel=${KERNEL:-"$base/boot/vmlinuz-7.0.0-14-generic"}
share=${VM_SHARE:-"$base/usr/share"}
root="$work/root"
ram=512
limit=100
compression=(gzip -1)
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
if [[ ${1:-} == guard ]]; then
    guard=${RHK_GUARD:-target/release/rhk-guard}
    limit=360
    cp "$guard" "$root/guard"
    cp target/release/examples/guest "$root/guest"
    "$root/guest" fixture > "$root/fixture"
    ldd "$guard" | awk '{for(i=1;i<=NF;i++)if($i~/^\//)print $i}' | while read -r lib; do
        cp --parents -L "$lib" "$root"
    done
    cp platform/linux/guard-vm-init "$root/init"
    if [[ ${RHK_TEST_BRAVE_ELF:-0} == 1 ]]; then
        # Only the installed program and its libraries enter this temporary image.
        browser=/snap/brave/current/opt/brave.com/brave/brave
        ram=1536
        limit=360
        compression=(cat)
        install -Dm755 "$browser" "$root/snap/brave/123/opt/brave.com/brave/brave"
        env -u LD_LIBRARY_PATH ldd "$browser" | awk '{for(i=1;i<=NF;i++)if($i~/^\//)print $i}' | while read -r lib; do
            cp --parents -L "$lib" "$root"
        done
    fi
    if [[ ${RHK_TEST_FIREFOX_ELF:-0} == 1 ]]; then
        src=/snap/firefox/current/usr/lib/firefox
        dest="$root/snap/firefox/123/usr/lib/firefox"
        ram=2304
        limit=480
        compression=(cat)
        mkdir -p "$dest"
        cp -L "$src"/{firefox,firefox-bin,*.so,dependentlibs.list,application.ini,platform.ini} "$dest/"
        for exe in "$src"/{firefox,libxul.so}; do
            LD_LIBRARY_PATH="$src" ldd "$exe" | grep -v /snap/ | awk '{for(i=1;i<=NF;i++)if($i~/^\//)print $i}' | while read -r lib; do
                cp --parents -L "$lib" "$root"
            done
        done
    fi
    marker=RHK_GUARD_SUCCESS
else
    cp platform/linux/vm-init "$root/init"
    marker=RHK_VM_SUCCESS
fi
(cd "$root"; find . -print0 | cpio --null -o --format=newc --owner=0:0 --quiet | "${compression[@]}" > "$work/init.gz")
timeout "$limit" "$qemu" -accel tcg -cpu max -m "$ram" -nodefaults -no-reboot -display none -serial stdio -nic none \
    -L "$share/qemu" -bios "$share/seabios/bios-256k.bin" -kernel "$kernel" -initrd "$work/init.gz" \
    -append 'console=ttyS0 quiet panic=1 rdinit=/init' | tee "$work/out"
grep -q "$marker" "$work/out"
