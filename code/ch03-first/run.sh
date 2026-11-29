#!/bin/sh
# Build, inspect, load and unload ch03_hello and its C twin, printing
# everything chapter 3 quotes.
set -e
cd "$(dirname "$0")"
sh build.sh >/dev/null
for ko in hello/ch03_hello.ko hello_c/ch03_hello_c.ko; do
  m=$(basename $ko .ko)
  echo "== modinfo $ko"
  modinfo $ko
  echo "== load $m with repeat=3, then with repeat=9"
  echo "ch03: $m" | sudo tee /dev/kmsg >/dev/null
  sudo insmod $ko repeat=3
  echo "parameters: $(ls /sys/module/$m/parameters/ 2>&1)"
  echo "repeat: $(cat /sys/module/$m/parameters/repeat 2>&1)"
  echo "taint: $(cat /sys/module/$m/taint)"
  grep "^$m " /proc/modules
  sudo rmmod $m
  sudo insmod $ko repeat=9 || echo "insmod exit status $?"
  sudo dmesg | sed -n "/ch03: $m\$/,\$p"
done
