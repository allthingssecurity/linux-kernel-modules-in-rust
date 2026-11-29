#!/bin/sh
# Inside the test kernel: load the ring module twice, once as written and
# once built with the bug; KUnit runs its tests at each load.
for ko in ring/ringtest.ko ring/ringtest-bug.ko; do
  echo "== insmod $ko"
  dmesg -C
  insmod "$ko" && rmmod ringtest
  dmesg
done
