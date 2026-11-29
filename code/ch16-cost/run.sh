#!/bin/sh
# Chapter 16: build everything, check that the C twin behaves like rlog6
# (fdinfo counters, the 4-writer stress test, bad buffers), then print the
# size and machine-code comparisons the chapter quotes. The measurements
# are separate: bench.sh, cross.sh, perf.sh, time.sh, pkgs.sh.
set -e
cd "$(dirname "$0")"
./build.sh >/dev/null
T=../ch06-locks/tools/target/release
echo "== rlog6_c"
sudo insmod rlog6_c/rlog6_c.ko
sudo chmod 0666 /dev/rlog
sh -c 'exec 3<>/dev/rlog; echo one >&3; echo two >&3;
  dd bs=512 count=1 status=none <&3; cat /proc/$$/fdinfo/3'
$T/rlogstress 4 50000
$T/efault
sudo rmmod rlog6_c
sudo dmesg | grep rlog6_c | tail -2
./config.sh
./size.sh
./disasm.sh
