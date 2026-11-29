#!/bin/sh
# Inside the test kernel: the same fio runs as bench.sh, now with rnull.
# This kernel has KASAN and lockdep: compare drivers within this run only.
cd "$(dirname "$0")"
export PASS0=${1:-0}
echo "# guest kernel $(uname -r): chapter 14 test kernel (KASAN, lockdep)"
# One pass takes about 14 minutes in this guest; run one pass per boot
# (PASS0=0, 1, 2) so other users of the VM get turns in between.
./bench.sh 1 8 rnull nullblk-nomem rblk-nocopy rblk nullblk brd
