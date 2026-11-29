#!/bin/sh
# Chapter 6: where a write's time goes with 2 writers, for each lock type.
# perf samples both CPUs for 3 s while rlogbench runs.
set -e
cd "$(dirname "$0")"
B=tools/target/release/rlogbench
for lock in mutex spin; do
  sudo insmod rlog/rlog6-$lock.ko
  sudo chmod 0666 /dev/rlog
  $B 2 5 64 > /tmp/perf-bench.txt &
  sleep 1
  sudo perf record -q -a -o /tmp/rlog6-$lock.data -- sleep 3 2>/dev/null
  wait
  echo "== rlog6-$lock, 2 writers: $(cat /tmp/perf-bench.txt)"
  sudo perf report -q -i /tmp/rlog6-$lock.data --no-children \
    --sort symbol --stdio 2>/dev/null | head -n 25
  sudo rmmod rlog6
done
