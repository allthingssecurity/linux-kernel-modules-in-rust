#!/bin/sh
# Chapter 16: rlog6 (chapter 6, Rust, Mutex) against its C twin rlog6_c,
# with ch16_rlog6_noovf (rlog6 without overflow checks) and /dev/null as
# the floor. Per run and target: write throughput with chapter 6's
# rlogbench (1 writer, 64-byte records, 5 s), then rlogop (write, read,
# write, read... for 5 s, each call timed). Everything pinned to CPU 1 with
# taskset; before each measurement, cyclictest's worst wakeup latency over
# 3 s on CPU 0. The targets take turns within a run, 5 runs.
set -e
cd "$(dirname "$0")"
B=../ch06-locks/tools/target/release/rlogbench
O=tools/target/release/rlogop
RUNS=${RUNS:-5}
ct() {
  sudo cyclictest -m -p 99 -t 1 -a 0 -i 1000 -q -D 3 |
    awk '/Max:/ { print $NF }'
}
load() {  # $1 target
  case $1 in
    null) return ;;
    rlog6) sudo insmod ../ch06-locks/rlog/rlog6.ko ;;
    rlog6_c) sudo insmod rlog6_c/rlog6_c.ko ;;
    ch16_rlog6_noovf) sudo insmod rlog6v/ch16_rlog6_noovf.ko ;;
  esac
  sudo chmod 0666 /dev/rlog
}
unload() { [ $1 = null ] || sudo rmmod $1; }
echo "# $(uname -r) $(nproc) CPUs $(grep -m1 'model name' /proc/cpuinfo)"
r=1
while [ $r -le $RUNS ]; do
  for t in null rlog6 rlog6_c ch16_rlog6_noovf; do
    dev=/dev/rlog; [ $t = null ] && dev=/dev/null
    load $t
    c=$(ct)
    echo "$t run $r write cyclictest_max_us $c $(taskset -c 1 $B 1 5 64 $dev)"
    c=$(ct)
    echo "$t run $r pair cyclictest_max_us $c $(taskset -c 1 $O 5 64 $dev)"
    unload $t
  done
  r=$((r + 1))
done
