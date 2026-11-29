#!/bin/sh
# Build chapter 6: rlog6 with a Mutex and with a SpinLock (two .ko files of
# the same module), the three lock-free attempts that must not build, and
# the tools.
set -e
cd "$(dirname "$0")"
make -C rlog clean >/dev/null
make -C rlog SPIN=1
cp rlog/rlog6.ko rlog/rlog6-spin.ko
make -C rlog
cp rlog/rlog6.ko rlog/rlog6-mutex.ko
for a in plain refcell static; do
  make -C nolock clean >/dev/null
  if make -C nolock ATTEMPT=$a >nolock/$a.log 2>&1; then
    echo "nolock $a: built (it should not have)"; exit 1
  fi
  echo "nolock $a: does not build, errors in nolock/$a.log"
done
(cd tools && cargo-1.91 build --release -q)
ls -l rlog/rlog6-*.ko tools/target/release/rlogbench \
  tools/target/release/rlogstress
