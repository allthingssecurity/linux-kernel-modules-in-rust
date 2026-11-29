#!/bin/sh
# Inside the test kernel: load rsoops with a record index that is missing.
dmesg -C
insmod oops/rsoops.ko index=1
echo "insmod exit status $?"
dmesg
grep rsoops /proc/modules
