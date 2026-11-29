#!/bin/sh
# The overflow demo. add=5 fits, checked=1 fails cleanly, and add=10
# panics: the kernel turns a Rust panic into BUG(), an oops that kills
# insmod and leaves the module half-loaded until reboot.
cd "$(dirname "$0")"
make -s -C panic clean; make -s -C panic 2>&1 | grep -v -E "^make|BTF" || true
sh load.sh panic/ch04_panic.ko add=5
sh load.sh panic/ch04_panic.ko add=10 checked=1
echo "== panic_on_oops: $(cat /proc/sys/kernel/panic_on_oops)"
sh load.sh panic/ch04_panic.ko add=10
echo "== after the oops"
grep ch04_panic /proc/modules || true
echo "\$ sudo rmmod ch04_panic"
sudo rmmod ch04_panic 2>&1 || echo "(rmmod exit status $?)"
sh ../ch02-lab/taint.sh
