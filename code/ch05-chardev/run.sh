#!/bin/sh
# Chapter 5: load rlog5, write and read records, take the error paths, then
# do the same with the C twin rlog5_c. Prints everything the chapter quotes.
set -e
cd "$(dirname "$0")"
./build.sh >/dev/null
EF=tools/target/release/efault
mark() { MARK=$(sudo dmesg | wc -l); }
newlog() { sudo dmesg | tail -n +$((MARK + 1)); }

echo "== kernel $(uname -r)"
mark
sudo insmod rlog/rlog5.ko
newlog
ls -l /dev/rlog
echo "major:minor $(cat /sys/class/misc/rlog/dev)"
sudo chmod 0666 /dev/rlog

echo "== three writes, then cat"
echo "first record" > /dev/rlog
printf 'no newline' > /dev/rlog
echo "third record" > /dev/rlog
cat /dev/rlog
echo "== cat again: the ring is empty"
cat /dev/rlog
echo "cat exit status $?"

echo "== one read per record"
echo "alpha" > /dev/rlog
echo "beta" > /dev/rlog
LC_ALL=C strace -e trace=read cat /dev/rlog 2>&1 | grep -v -e ELF -e "^+++"

echo "== a 300-byte record"
head -c 300 /dev/zero | tr '\0' x > /dev/rlog || echo "write failed"
echo "== a 16-byte read buffer"
echo "a record longer than sixteen bytes" > /dev/rlog
dd if=/dev/rlog bs=16 count=1 2>&1 || true
cat /dev/rlog

echo "== 200 writes into 128 slots"
i=1
while [ $i -le 200 ]; do echo "record $i" > /dev/rlog; i=$((i + 1)); done
cat /dev/rlog > /tmp/rlog5.out
wc -l < /tmp/rlog5.out
head -n 1 /tmp/rlog5.out
tail -n 1 /tmp/rlog5.out

echo "== bad buffers (rlog5)"
$EF
echo "== writev and lseek"
tools/target/release/vecio

echo "== an open file and the module's use count"
sleep 3 < /dev/rlog &
sleep 1
lsmod | grep -e '^Module' -e '^rlog'
wait
mark
sudo rmmod rlog5
newlog

echo "== the C twin"
mark
sudo insmod rlog_c/rlog5_c.ko
sudo chmod 0666 /dev/rlog
echo "first record" > /dev/rlog
cat /dev/rlog
sleep 3 < /dev/rlog &
sleep 1
lsmod | grep -e '^Module' -e '^rlog'
wait
echo "== bad buffers (rlog5_c)"
$EF
sudo rmmod rlog5_c
echo "== bad buffers (rlog5_c wrong_efault=1)"
sudo insmod rlog_c/rlog5_c.ko wrong_efault=1
sudo chmod 0666 /dev/rlog
$EF
sudo rmmod rlog5_c
newlog

echo "== sizes"
size rlog/rlog5.ko rlog_c/rlog5_c.ko
