#!/bin/sh
# Runs inside the guest: for each step, load ch11_eduN, show what the
# kernel and sysfs say, unbind and unload it.  Usage: ./guest.sh STEP...
cd "$(dirname "$0")"
t() { echo "\$ $1"; sh -c "$1"; }
log() { sudo dmesg -c -t; }
DEV=$(basename "$(dirname "$(grep -l 0x11e8 /sys/bus/pci/devices/*/device)")")
sudo dmesg -C
echo "== kernel $(uname -r), edu at $DEV"
t "lspci -nn -s $DEV"
t "cat /sys/bus/pci/devices/$DEV/class"
for n in "$@"; do
  echo "== step $n"
  t "sudo setpci -s $DEV COMMAND"
  t "sudo insmod edu$n/ch11_edu$n.ko"; log
  t "readlink /sys/bus/pci/devices/$DEV/driver"
  [ "$n" -ge 4 ] && t "grep ch11 /proc/interrupts"
  [ "$n" -ge 2 ] && t "grep -B1 ch11 /proc/iomem"
  t "sudo setpci -s $DEV COMMAND"
  t "echo $DEV | sudo tee /sys/bus/pci/drivers/ch11_edu$n/unbind"; log
  t "sudo setpci -s $DEV COMMAND"
  t "sudo rmmod ch11_edu$n"; log
done
