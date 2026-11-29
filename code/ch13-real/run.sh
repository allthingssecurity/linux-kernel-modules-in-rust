#!/bin/sh
# What Ubuntu's 7.0 kernel ships of the real Rust drivers: which binder and
# which Asix PHY driver are modules, in which language, and binderfs live.
set -e
cd "$(dirname "$0")"
./build.sh
K=$(uname -r)
echo "== config"
grep -E "ANDROID_BINDER|AX88796B|RUST_PHYLIB|DRM_PANIC_SCREEN" /boot/config-$K
grep -E "NOVA_CORE|DRM_NOVA|BLK_DEV_RUST" /boot/config-$K
rust_syms() { # module: count v0-mangled Rust symbols in its .ko
    f=$(modinfo -n $1)
    case $f in *.zst) zstd -qdc $f > /tmp/m.ko ;; *) cp $f /tmp/m.ko ;; esac
    echo "$1: $(nm /tmp/m.ko | wc -l) symbols, $(nm /tmp/m.ko |
        grep -c " _RN") Rust (_RN...), e.g. $(nm /tmp/m.ko |
        grep -m1 -oE "[a-z0-9_]*(ioctl|read_status|soft_reset)[a-z0-9_]*")"
    rm -f /tmp/m.ko
}
for m in binder_linux ax88796b; do
    echo "== modinfo $m"
    modinfo $m |
        grep -E "^(filename|description|author|license|parm|depends|intree)"
    rust_syms $m
done
echo "== load binder_linux, mount binderfs"
sudo dmesg -C
lsmod | grep -q "^binder_linux " || sudo modprobe binder_linux
grep "^binder_linux " /proc/modules
sudo mkdir -p /dev/binderfs
mountpoint -q /dev/binderfs ||
    sudo mount -t binder -o stats=global binder /dev/binderfs
grep binder /proc/mounts
ls -l /dev/binderfs
echo "== a device of our own"
sudo binderctl/target/release/binderctl /dev/binderfs kmodbook
ls -l /dev/binderfs | grep -v "^total"
sudo ls /dev/binderfs/binder_logs
sudo head -3 /dev/binderfs/binder_logs/stats
sudo umount /dev/binderfs
sudo rmmod binder_linux 2>&1 || true
echo "== load ax88796b"
sudo modprobe ax88796b
ls /sys/bus/mdio_bus/drivers | grep -i asix
sudo rmmod ax88796b
sudo dmesg | sed "s/^\[[ 0-9.]*\] //"
