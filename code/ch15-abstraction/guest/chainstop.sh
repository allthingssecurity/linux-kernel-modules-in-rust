#!/bin/sh
# Inside the test kernel: two notifiers from the first version of the
# abstraction; the first fails every Going event. Watch who hears what.
C=${KDIR%/kernel/linux-7.0}/code
dmesg -C
insmod $C/ch15-abstraction/v1/chainstop.ko
insmod $C/ch14-debug/ring/ringtest.ko
rmmod ringtest
rmmod chainstop
dmesg | grep -E "chainstop"
