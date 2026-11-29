#!/bin/sh
# Inside the test kernel: load modwatch, then load and unload a module
# while it watches, try to load the module it refuses, and unload it.
# vm.sh passes KDIR=/home/USER/kernel/linux-7.0; the code is next to it.
C=${KDIR%/kernel/linux-7.0}/code
dmesg -C
insmod $C/ch15-abstraction/modwatch/modwatch.ko
echo "== insmod ringtest.ko"; insmod $C/ch14-debug/ring/ringtest.ko
echo "== rmmod ringtest"; rmmod ringtest
echo "== insmod rsoops.ko"; insmod $C/ch14-debug/oops/rsoops.ko
echo "insmod exit status $?"
rmmod modwatch
echo "== dmesg"
dmesg | grep -E "modwatch|rsoops"
