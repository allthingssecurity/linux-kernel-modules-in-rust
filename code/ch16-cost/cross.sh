#!/bin/sh
# Chapter 16: the cost of a call through rust/helpers. Loads ch16_cross
# (Rust) and ch16_cross_c (C) in turn, 5 times each, pinned to CPU 1; each
# load times 10 million rounds of four loops and logs picoseconds per round.
# Before each load, cyclictest's worst wakeup latency over 3 s on CPU 0.
set -e
cd "$(dirname "$0")"
RUNS=${RUNS:-5}
ct() {
  sudo cyclictest -m -p 99 -t 1 -a 0 -i 1000 -q -D 3 |
    awk '/Max:/ { print $NF }'
}
echo "# $(uname -r) $(nproc) CPUs $(grep -m1 'model name' /proc/cpuinfo)"
r=1
while [ $r -le $RUNS ]; do
  for m in ch16_cross ch16_cross_c; do
    d=cross; [ $m = ch16_cross_c ] && d=cross_c
    c=$(ct)
    mark=$(sudo dmesg | wc -l)
    sudo taskset -c 1 insmod $d/$m.ko
    l=$(sudo dmesg | tail -n +$((mark + 1)) | grep "ps/round" | sed 's/.*ps/ps/')
    sudo rmmod $m
    echo "$m run $r cyclictest_max_us $c $l"
  done
  r=$((r + 1))
done
