#!/bin/sh
# Chapter 16: where the time goes in rlog6 and rlog6_c. perf samples CPU 1
# (timer-based: E2 VMs expose no hardware counters) for 4 s while one
# pinned writer runs (rlogbench), then while rlogop alternates writes and
# reads. Prints the top symbols of each profile.
set -e
cd "$(dirname "$0")"
B=../ch06-locks/tools/target/release/rlogbench
O=tools/target/release/rlogop
prof() {  # $1 label, then the command
  l=$1; shift
  taskset -c 1 "$@" > /tmp/ch16-perf-out.txt &
  sleep 1
  sudo perf record -q -C 1 -o /tmp/ch16-$l.data -- sleep 4 2>/dev/null
  wait
  echo "== $l: $(cat /tmp/ch16-perf-out.txt)"
  sudo perf report -q -i /tmp/ch16-$l.data --no-children --sort symbol \
    --stdio 2>/dev/null | grep -v "^$" | head -n 30
}
for m in rlog6 rlog6_c; do
  if [ $m = rlog6 ]; then sudo insmod ../ch06-locks/rlog/rlog6.ko
  else sudo insmod rlog6_c/rlog6_c.ko; fi
  sudo chmod 0666 /dev/rlog
  prof $m-write $B 1 6 64
  prof $m-pair $O 6 64
  sudo rmmod $m
done
