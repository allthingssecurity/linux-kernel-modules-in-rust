#!/bin/sh
# Inside the test kernel: does rnull's module stay pinned while its disk
# is open? Its disks are configfs directories, and configfs takes a module
# reference for each directory it creates.
cd "$(dirname "$0")"
. ./targets.sh
modprobe rnull_mod
mkdir $RN
for kv in blocksize=4096 size=16 irqmode=0 power=1; do
    echo ${kv#*=} > $RN/${kv%=*}
done
exec 3</dev/rnull0
lsmod | grep -E "^(Module|rnull_mod) "
rmmod rnull_mod 2>&1 || true
exec 3<&-
echo 0 > $RN/power; rmdir $RN
lsmod | grep -E "^rnull_mod "
rmmod rnull_mod && echo "rmmod rnull_mod: succeeded after rmdir"
