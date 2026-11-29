#!/bin/sh
# Chapter 2's check that the lab works: build the probe module, load it,
# look at the kernel log and the taint, unload it.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
cd "$HERE/../probe/hello"
make clean >/dev/null
make 2>&1
ls -l rust_hello.ko
modinfo rust_hello.ko | grep -E "^(name|license|vermagic|sig)"
echo "== before: $(cat /proc/sys/kernel/tainted)"
echo "ch02: insmod rust_hello" | sudo tee /dev/kmsg >/dev/null
sudo insmod rust_hello.ko
echo "== /sys/module/rust_hello/taint: $(cat /sys/module/rust_hello/taint)"
sudo rmmod rust_hello
sudo dmesg | sed -n "/ch02: insmod rust_hello/,\$p"
sh "$HERE/taint.sh"
