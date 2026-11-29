#!/bin/sh
# Chapter 9, the safe half (kmod1): drop order on unload and on a failed
# init, rlog9's unload sequence, and who holds the module while a file is
# open. The tests that can oops are in vng-all.sh, for knest1.
cd "$(dirname "$0")"
./build.sh >/dev/null 2>&1 || { echo "build failed"; exit 1; }
t() { echo "\$ $1"; sh -c "$1" 2>&1; }
mark() { MARK=$(sudo dmesg | wc -l); }
newlog() { sudo dmesg | tail -n +$((MARK + 1)) | sed "s/^\[[ 0-9.]*\] //"; }

echo "== ch09_order: unload"
mark; t "sudo insmod order/ch09_order.ko"; t "sudo rmmod ch09_order"; newlog
for n in 3 1; do
  echo "== ch09_order: init fails at step $n"
  mark; t "sudo insmod order/ch09_order.ko fail_at=$n"; newlog
done

echo "== rlog9: who holds the module"
mark
t "sudo insmod rlog/rlog9.ko records=16 period=5"
sudo chmod 0666 /dev/rlog
exec 3</dev/rlog
t "lsmod | grep -E '^(Module|rlog9) '"
t "sudo rmmod rlog9"
exec 3<&-
t "lsmod | grep -E '^rlog9 '"
echo "== rlog9: unloading, step by step"
t "sudo rmmod rlog9"
newlog
