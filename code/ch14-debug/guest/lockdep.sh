#!/bin/sh
# Inside the test kernel: take two Rust mutexes in both orders and let
# lockdep report it; then list the lock classes lockdep knows by name.
dmesg -C
insmod lockorder/lockorder.ko
dmesg
echo "== lock classes in /proc/lockdep"
grep -E "lockorder" /proc/lockdep
