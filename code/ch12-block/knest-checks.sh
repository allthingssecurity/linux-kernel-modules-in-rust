#!/bin/sh
# Run inside the test kernel (./knest.sh ./knest-checks.sh): the gendisk
# leak count for rblk and the C drivers, then the unload-while-open test.
cd "$(dirname "$0")"
echo "# $(uname -r) (chapter 14 test kernel: KASAN, lockdep), $(date -u +%F)"
./leak.sh rblk 30
./leak.sh null_blk 30
./leak.sh brd 30
./leak.sh rblk 30
./lifetime.sh
echo "== dmesg after the close"
dmesg | sed "s/^\[[ 0-9.]*\] //" | tail -120
