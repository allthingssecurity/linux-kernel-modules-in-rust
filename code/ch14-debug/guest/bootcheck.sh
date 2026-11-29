#!/bin/sh
# Inside the test kernel: what booted, and do the Rust drivers load?
uname -a
cat /proc/cmdline
nproc
for m in rnull_mod null_blk brd ax88796b_rust rust_minimal; do
  modprobe $m && echo "modprobe $m: ok"
done
lsmod
grep binder /proc/filesystems
dmesg | grep -i -E "kasan|lockdep|rust|binder" | head -20
