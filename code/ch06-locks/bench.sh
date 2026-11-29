#!/bin/sh
# Chapter 6: what the lock costs. Writes per second into /dev/rlog for 1, 2
# and 4 writer threads, rlog6 built with a Mutex and with a SpinLock, 5 runs
# each, 64-byte records, 5 s per run, threads not pinned (2 vCPUs). Writes to
# /dev/null are the floor: the same system calls with no driver work.
# Before each run, cyclictest's worst wakeup latency over 3 s on CPU 0.
set -e
cd "$(dirname "$0")"
B=tools/target/release/rlogbench
RUNS=${RUNS:-5}
ct() {
  sudo cyclictest -m -p 99 -t 1 -a 0 -i 1000 -q -D 3 |
    awk '/Max:/ { print $NF }'
}
one() {  # $1 label, $2 device
  for w in 1 2 4; do
    r=1
    while [ $r -le $RUNS ]; do
      c=$(ct)
      echo "$1 run $r cyclictest_max_us $c $($B $w 5 64 $2)"
      r=$((r + 1))
    done
  done
}
echo "# $(uname -r) $(nproc) CPUs $(grep -m1 'model name' /proc/cpuinfo)"
one null /dev/null
for lock in mutex spin; do
  sudo insmod rlog/rlog6-$lock.ko
  sudo chmod 0666 /dev/rlog
  one $lock /dev/rlog
  sudo rmmod rlog6
done
