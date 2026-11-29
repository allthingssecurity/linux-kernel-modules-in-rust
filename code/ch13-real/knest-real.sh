#!/bin/sh
# Inside chapter 14's test kernel (./knest.sh ./knest-real.sh): the Rust
# Binder (built in) with binderfs and binderctl, and the Rust Asix PHY
# driver as a module.
cd "$(dirname "$0")"
echo "# guest kernel $(uname -r): chapter 14 test kernel"
echo "== Binder at boot"
dmesg | grep -i -E "binder" | sed "s/^\[[ 0-9.]*\] //"
grep -E "ANDROID_BINDER|AX88796B|RUST_PHYLIB" /proc/config.gz 2>/dev/null ||
    grep -E "ANDROID_BINDER|AX88796B|RUST_PHYLIB" "$KDIR/.config"
grep binder /proc/filesystems
mkdir -p /dev/binderfs
mount -t binder -o stats=global binder /dev/binderfs
grep binder /proc/mounts
ls -l /dev/binderfs
echo "== a device of our own, binderctl built from the same source"
binderctl/target/release/binderctl /dev/binderfs kmodbook
ls -l /dev/binderfs | grep -v "^total"
head -3 /dev/binderfs/binder_logs/stats 2>&1
umount /dev/binderfs
echo "== the Rust Asix PHY driver"
modinfo ax88796b_rust |
    grep -E "^(filename|name|description|author|license|alias)"
f=$(modinfo -n ax88796b_rust)
echo "ax88796b_rust: $(nm $f | wc -l) symbols," \
    "$(nm $f | grep -c " _RN") Rust (_RN...)"
modprobe ax88796b_rust
lsmod | grep -E "^(Module|ax88796b)"
ls /sys/bus/mdio_bus/drivers | grep -i asix
rmmod ax88796b_rust && echo "rmmod ax88796b_rust: ok"
dmesg | tail -3 | sed "s/^\[[ 0-9.]*\] //"
