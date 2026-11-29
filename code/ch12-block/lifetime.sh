#!/bin/sh
# Two lifetime checks on rblk, meant for a throwaway test kernel (the
# second one can oops): who pins the module while the disk is open, and
# what happens when it is unloaded underneath an open file descriptor.
cd "$(dirname "$0")"
dmesg -C
insmod rblk/rblk.ko size_mib=16
modprobe brd rd_nr=1 rd_size=16384
udevadm settle
exec 3</dev/rblk0 4</dev/ram0
echo "== lsmod with /dev/rblk0 and /dev/ram0 open"
lsmod | grep -E "^(Module|rblk|brd) "
echo "== rmmod brd"; rmmod brd 2>&1
echo "== rmmod rblk"; rmmod rblk 2>&1 && echo "rmmod rblk: succeeded"
ls /sys/block | grep -E "rblk|ram" || echo "(no rblk0 in /sys/block)"
echo "== close the descriptor"
exec 3<&- 4<&-
sleep 1
echo "== dmesg"
dmesg | sed "s/^\[[ 0-9.]*\] //" | head -60
