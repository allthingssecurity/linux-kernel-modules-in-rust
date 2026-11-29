#!/bin/sh
# Chapter 8: rlog8's control plane. Module parameters and their limits,
# the ioctls, debugfs, the sysfs attribute, and the parameter types that
# do not build. Prints everything the chapter quotes.
cd "$(dirname "$0")"
./build.sh >/dev/null 2>&1 || { echo "build failed"; exit 1; }
K=rlog/rlog8.ko
C=tools/target/release/rlogctl
t() { echo "\$ $1"; sh -c "$1" 2>&1; }
mark() { MARK=$(sudo dmesg | wc -l); }
newlog() { sudo dmesg | tail -n +$((MARK + 1)) | sed "s/^\[[ 0-9.]*\] //"; }

echo "== the parameters, as modinfo sees them"
t "modinfo -F parm $K"

echo "== parameters that load, and where they are not"
mark
t "sudo insmod $K records=16 period=0"
newlog
t "ls /sys/module/rlog8"
t "ls /sys/module/rlog8/parameters"
t "sudo rmmod rlog8"

echo "== values the kernel crate or rlog8 refuse"
for a in records=0 records=5000 records=-1 records=abc records=99999999999 \
    records period=3601; do
  mark
  t "sudo insmod $K $a"
  newlog
done
echo "== values that load, perhaps not as meant"
for a in records=0x20 records=020 "records=8 records=64" "colour=blue"; do
  mark
  t "sudo insmod $K $a"
  newlog
  sudo rmmod rlog8 2>/dev/null
done

echo "== the ioctls"
mark
sudo insmod $K records=16 period=0
sudo chmod 0666 /dev/rlog
i=1; while [ $i -le 20 ]; do echo "record $i" > /dev/rlog; i=$((i + 1)); done
t "$C stats"
t "$C limit 8"
t "$C stats"
t "$C limit 0"
t "$C limit 17"
t "$C ro-clear"
t "$C clear"
t "$C badcmd"
t "$C badptr"
t "strace -e trace=ioctl -e signal=none $C stats 2>&1 | grep -v ^Rlog"

echo "== debugfs"
for i in 1 2 3; do echo "debug $i" > /dev/rlog; done
t "sudo ls -l /sys/kernel/debug/rlog8"
t "sudo cat /sys/kernel/debug/rlog8/stats"
t "sudo cat /sys/kernel/debug/rlog8/records"
t "sudo cat /sys/kernel/debug/rlog8/records"
t "echo 2 | sudo tee /sys/kernel/debug/rlog8/limit"
t "sudo cat /sys/kernel/debug/rlog8/records"
t "echo 0 | sudo tee /sys/kernel/debug/rlog8/limit"
t "echo many | sudo tee /sys/kernel/debug/rlog8/limit"
t "cat /sys/kernel/debug/rlog8/stats"
t "timeout 1 cat /dev/rlog"

echo "== sysfs"
t "ls /sys/class/misc/rlog"
t "ls -l /sys/class/misc/rlog/limit"
t "cat /sys/class/misc/rlog/limit"
t "echo 4 > /sys/class/misc/rlog/limit"

t "sudo rmmod rlog8"
newlog

echo "== parameter types the module! macro refuses"
make -C badparam 2>&1 | grep -v -e "^make" -e "compiler differs" \
  -e "built by" -e "You are using" -e "^$"
