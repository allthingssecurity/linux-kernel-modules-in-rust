#!/bin/sh
# Build chapter 16: the C twin rlog6_c, two renamed copies of chapter 6's
# rlog6 (one without overflow checks), the helper microbenchmark and its C
# twin, the tools, and the Rust/C pairs of chapters 3 to 6 that size.sh
# compares. Prints how long each module took to build (time.sh is the
# careful build-time measurement).
set -e
cd "$(dirname "$0")"
C=..
# rlog6v: chapter 6's source, renamed so module names stay unique.
for m in ch16_rlog6 ch16_rlog6_noovf; do
  sed "s/name: \"rlog6\"/name: \"$m\"/" $C/ch06-locks/rlog/rlog6.rs \
    > rlog6v/$m.rs
done
cp $C/ch06-locks/rlog/ring.rs rlog6v/ring.rs
for d in rlog6v rlog6_c cross cross_c $C/ch03-first/hello \
  $C/ch03-first/hello_c $C/ch04-rules/errno $C/ch04-rules/errno_c \
  $C/ch05-chardev/rlog $C/ch05-chardev/rlog_c $C/ch06-locks/rlog; do
  make -C $d clean >/dev/null
  s=$(date +%s.%N)
  make -C $d >$d/build.log 2>&1 || { cat $d/build.log; exit 1; }
  e=$(date +%s.%N)
  if grep -q -i "warning" $d/build.log; then grep -i -A5 warning $d/build.log; fi
  echo "built $d in $(echo "$e - $s" | bc) s"
done
(cd tools && cargo-1.91 build --release -q)
(cd $C/ch06-locks/tools && cargo-1.91 build --release -q)
ls -l rlog6v/*.ko rlog6_c/*.ko cross/*.ko cross_c/*.ko tools/target/release/rlogop
