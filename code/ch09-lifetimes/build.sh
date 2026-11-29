#!/bin/sh
# Build chapter 9: rlog9 (and, with MODGET=1, its workaround variant in
# rlog-modget/), ch09_work and ch09_order. KVER picks the kernel to build
# for: on knest1, which runs the -gcp kernel, KVER=7.0.0-44-generic builds
# for the generic kernel that vng boots. Chapter 8's rlog8 is built too,
# because the unload tests start from it.
set -e
cd "$(dirname "$0")"
KDIR=/lib/modules/${KVER:-$(uname -r)}/build
make -s -C ../ch08-controls/rlog KDIR="$KDIR"
make -s -C rlog KDIR="$KDIR"
rm -rf rlog-modget && mkdir rlog-modget
cp rlog/Kbuild rlog/Makefile rlog/*.rs rlog-modget/
make -s -C rlog-modget KDIR="$KDIR" MODGET=1
make -s -C work KDIR="$KDIR"
make -s -C order KDIR="$KDIR"
(cd tools && cargo-1.91 build --release -q)
ls -l ../ch08-controls/rlog/rlog8.ko rlog/rlog9.ko rlog-modget/rlog9.ko \
  work/ch09_work.ko order/ch09_order.ko
