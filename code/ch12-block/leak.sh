#!/bin/sh
# Load and unload a block driver 20 (or [times]) times and count, before
# and after, the objects in the slab caches that hold a disk's block-device
# inode and its request queue. A driver that frees its disk leaves the
# counts unchanged.
# Usage: ./leak.sh rblk|null_blk|brd [times]
set -e
cd "$(dirname "$0")"
objs() { # active objects of a slab cache, after dropping clean caches
    sync; echo 2 | sudo tee /proc/sys/vm/drop_caches >/dev/null; sleep 3
    sudo awk -v c="$1" "\$1 == c { print \$2 }" /proc/slabinfo
}
load() {
    case $1 in
    rblk) sudo insmod rblk/rblk.ko size_mib=4 ;;
    null_blk) sudo modprobe null_blk nr_devices=1 ;;
    brd) sudo modprobe brd rd_nr=1 rd_size=4096 ;;
    esac
    udevadm settle
}
M=$1; N=${2:-20}
! lsmod | grep -q "^$M " || sudo rmmod $M
b0=$(objs bdev_cache); q0=$(objs request_queue)
for i in $(seq 1 $N); do load $M; sudo rmmod $M; done
udevadm settle
b1=$(objs bdev_cache); q1=$(objs request_queue)
echo "$M x$N: bdev_cache $b0 -> $b1, request_queue $q0 -> $q1"
