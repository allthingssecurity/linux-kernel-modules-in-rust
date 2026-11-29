#!/bin/sh
# Chapter 7: blocking reads, O_NONBLOCK, signals, poll, follow mode and the
# stats timer on rlog7. Prints everything the chapter quotes.
set -e
cd "$(dirname "$0")"
./build.sh >/dev/null 2>&1
T=tools/target/release
mark() { MARK=$(sudo dmesg | wc -l); }
newlog() { sudo dmesg | tail -n +$((MARK + 1)); }
ms() { echo $(( $(date +%s%N) / 1000000 )); }

mark
sudo insmod rlog/rlog7.ko
sudo chmod 0666 /dev/rlog
newlog

echo "== empty ring, O_NONBLOCK"
dd if=/dev/rlog iflag=nonblock bs=512 count=1 2>&1 | head -n 1 || true
$T/rlogcat; echo "rlogcat exit status $?"

echo "== empty ring, blocking read; a writer comes after 2 s"
(sleep 2; echo "late record" > /dev/rlog) &
t0=$(ms); head -n 1 /dev/rlog; echo "head waited $(( $(ms) - t0 )) ms"
wait

echo "== a sleeping reader"
cat /dev/rlog > /dev/null &
sleep 1
P=$(pgrep -n -x cat)
ps -o pid,stat,wchan:20,cmd -p $P
sudo cat /proc/$P/stack
kill $P; wait $P 2>/dev/null || true

echo "== Ctrl-C (SIGINT) on a blocked cat, seen by strace"
# A background job of a script starts with SIGINT ignored; env undoes that.
strace -o /tmp/rlog7-int.txt -e trace=read \
  env --default-signal=INT cat /dev/rlog &
sleep 1; kill -INT $(pgrep -n -x cat); sleep 0.5
grep -v -e ELF -e "^read(3, \"\"" -e locale -e "Locale" /tmp/rlog7-int.txt

echo "== SIGSTOP and SIGCONT on a blocked cat"
strace -o /tmp/rlog7-stop.txt -e trace=read cat /dev/rlog &
sleep 1; P=$(pgrep -n -x cat)
kill -STOP $P; sleep 0.5; kill -CONT $P; sleep 0.5
echo "after the stop" > /dev/rlog; sleep 0.5; kill $P; sleep 0.5
grep -v -e ELF -e "^read(3, \"\"" -e locale -e "Locale" /tmp/rlog7-stop.txt

echo "== SIGALRM with and without SA_RESTART"
$T/intr norestart
(sleep 3; echo "written at 3 s" > /dev/rlog) &
$T/intr restart
wait

echo "== poll and epoll"
$T/pollcheck /dev/rlog
sudo $T/pollcheck /dev/kmsg end

echo "== follow mode: two followers share the records"
$T/rlogcat -f > /tmp/f1 & F1=$!
$T/rlogcat -f > /tmp/f2 & F2=$!
sleep 0.5
i=1
while [ $i -le 10 ]; do echo "shared $i" > /dev/rlog; i=$((i + 1)); done
sleep 0.5; kill $F1 $F2; wait 2>/dev/null || true
echo "-- follower 1:"; cut -c 1-60 /tmp/f1
echo "-- follower 2:"; cut -c 1-60 /tmp/f2

echo "== follow mode: a stopped follower misses records"
$T/rlogcat -f > /tmp/f3 & F3=$!
sleep 0.3
for i in 1 2 3; do echo "before $i" > /dev/rlog; done
sleep 0.3; kill -STOP $F3
i=1
while [ $i -le 200 ]; do echo "during $i" > /dev/rlog; i=$((i + 1)); done
kill -CONT $F3; sleep 0.5; kill $F3; wait 2>/dev/null || true
head -n 5 /tmp/f3 | cut -c 1-60
echo "..."
tail -n 1 /tmp/f3
echo "follower 3 printed $(wc -l < /tmp/f3) lines"

echo "== the stats timer"
mark
cat /dev/rlog > /dev/null & C1=$!
cat /dev/rlog > /dev/null & C2=$!
sleep 0.5
for i in $(seq 1 50); do echo "tick $i" > /dev/rlog; done
sleep 0.5
cat /dev/rlog > /dev/null & C3=$!
sleep 11
newlog
kill $C1 $C2 $C3; wait 2>/dev/null || true

mark
sudo rmmod rlog7
newlog
