#!/bin/sh
# Inside the test kernel: unload rblk under an open descriptor, then print
# the whole kernel log (the oops lands in the closing process).
cd "$(dirname "$0")"
echo "# $(uname -r) (chapter 14 test kernel: KASAN, lockdep), $(date -u +%F)"
./lifetime.sh
sleep 3
echo "== full dmesg"
dmesg | sed "s/^\[[ 0-9.]*\] //" | grep -v -E "^(kunit|    # |    ok|ok )" |
    sed -n "/rblk: rblk0/,\$p"
