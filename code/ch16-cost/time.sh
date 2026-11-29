#!/bin/sh
# Chapter 16: build time. Three clean builds of each Rust/C pair, timed
# whole (wall clock, peak memory of the biggest process), then one build
# with every rustc and gcc call timed on its own. Run build.sh first (it
# generates rlog6v's sources).
set -e
cd "$(dirname "$0")"
C=..
RUSTBIN=/usr/lib/rust-1.91/bin
GCC=x86_64-linux-gnu-gcc-13
echo "# $(uname -r) $(nproc) CPUs, $(free -m | awk '/Mem:/ { print $2 }') MB"
for d in $C/ch03-first/hello $C/ch03-first/hello_c $C/ch06-locks/rlog \
  rlog6_c; do
  for r in 1 2 3; do
    make -C $d clean >/dev/null
    /usr/bin/time -f "$(basename $(dirname $d))/$(basename $d) run $r: %e s wall, %U s user, %S s sys, %M KB peak" \
      make -C $d >/dev/null 2>/tmp/ch16-time.txt || cat /tmp/ch16-time.txt
    tail -1 /tmp/ch16-time.txt
  done
done
echo "== each compiler call, one build each"
K=/lib/modules/$(uname -r)/build
for d in $C/ch03-first/hello $C/ch03-first/hello_c $C/ch06-locks/rlog \
  rlog6_c; do
  echo "-- $d"
  make -C $d clean >/dev/null
  make -C $K M=$(cd $d && pwd) \
    RUSTC="/usr/bin/time -f rustc:%es:%MKB $RUSTBIN/rustc" \
    CC="/usr/bin/time -f gcc:%es:%MKB $GCC" \
    RUSTFMT=$RUSTBIN/rustfmt BINDGEN=bindgen-0.65 modules 2>&1 |
    grep -E "^(rustc|gcc):" | sort | uniq -c
done
