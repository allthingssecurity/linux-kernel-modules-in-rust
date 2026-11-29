#!/bin/sh
# Boot the test kernel with QEMU's gdb stub (vng --debug adds -s, port
# 1234), attach gdb from the host, break in a Rust function of uafc_arc.
cd "$(dirname "$0")" || exit 1
K=$HOME/kernel/linux-7.0
./vm.sh guest/gdb-guest.sh --debug --append nokaslr > /tmp/gdb-guest.log \
  2>&1 &
# The guest needs about 30 s to boot (KUnit runs at boot) and insmod.
sleep 40
gdb -q -batch -iex "add-auto-load-safe-path $K" -x gdb/uafc_arc.gdb \
  "$K/vmlinux" 2>&1
wait
echo "== guest output"; cat /tmp/gdb-guest.log
