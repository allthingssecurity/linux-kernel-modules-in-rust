#!/bin/sh
# Build rblk, load it, check that what we write is what we read back,
# put a file system on it, and unload it. Prints what chapter 12 quotes.
set -e
cd "$(dirname "$0")"
./build.sh >/dev/null
echo "== modinfo"
modinfo rblk/rblk.ko | grep -E "^(name|description|parm|license)"
! lsmod | grep -q "^rblk " || sudo rmmod rblk
sudo dmesg -C
sudo insmod rblk/rblk.ko size_mib=256
echo "== dmesg"
sudo dmesg | sed 's/^\[[ 0-9.]*\] //'
echo "== lsblk and queue settings"
lsblk -o NAME,SIZE,LOG-SEC,PHY-SEC,ROTA,SCHED /dev/rblk0
cat /sys/block/rblk0/queue/nr_requests /sys/block/rblk0/queue/max_sectors_kb
ls /sys/block/rblk0/mq
echo "== write a random file, read it back"
head -c 64M /dev/urandom > /tmp/rblk-in
sudo dd if=/tmp/rblk-in of=/dev/rblk0 bs=1M oflag=direct status=none
sudo dd if=/dev/rblk0 of=/tmp/rblk-out bs=1M count=64 iflag=direct status=none
cmp /tmp/rblk-in /tmp/rblk-out && echo "64 MiB: identical"
sudo rm -f /tmp/rblk-in /tmp/rblk-out
echo "== fio verify, 4k and 128k random writes, io_uring, depth 32"
for bs in 4k 128k; do
    sudo fio --name=verify --filename=/dev/rblk0 --rw=randwrite --bs=$bs \
        --direct=1 --ioengine=io_uring --iodepth=32 --size=256M \
        --verify=crc32c --do_verify=1 | grep -E "err=|WRITE:|READ:" |
        sed "s/^ */bs=$bs: /; s/, pid=.*//"
done
echo "== misaligned buffers"
sudo python3 misaligned.py /dev/rblk0
echo "== ext4 on rblk0"
sudo mkfs.ext4 -q -F /dev/rblk0
sudo mkdir -p /mnt/rblk && sudo mount /dev/rblk0 /mnt/rblk
sudo cp -r /usr/share/doc/linux-lib-rust-$(uname -r) /mnt/rblk/doc
(cd /usr/share/doc/linux-lib-rust-$(uname -r) && sha256sum *) > /tmp/a
(cd /mnt/rblk/doc && sha256sum *) > /tmp/b
sudo umount /mnt/rblk && sudo mount /dev/rblk0 /mnt/rblk
(cd /mnt/rblk/doc && sha256sum *) > /tmp/c
cmp /tmp/a /tmp/b && cmp /tmp/a /tmp/c && echo "files survive umount/mount"
df -h /mnt/rblk | tail -1
echo "== lsmod while mounted"
lsmod | grep -E "^(Module|rblk)"
sudo umount /mnt/rblk
echo "== unload"
sudo rmmod rblk
sudo dmesg | tail -3 | sed 's/^\[[ 0-9.]*\] //'
