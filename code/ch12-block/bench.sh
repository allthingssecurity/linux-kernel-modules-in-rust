#!/bin/sh
# fio against rblk, C null_blk and brd: 4 KiB random reads and writes,
# queue depth 1 and 32, io_uring and libaio. Every target gets 1 GiB, is
# filled once with a sequential write (so every page is allocated before
# we measure), and has no I/O scheduler. fio runs on CPU 1; cyclictest
# runs on CPU 0 during every run and its worst pause is printed last.
# Latency is fio's lat (submission to completion): these devices complete
# inside the submit call, so fio's clat would read close to zero.
# Usage: ./bench.sh [passes] [seconds] [targets...]
set -e
cd "$(dirname "$0")"
PASSES=${1:-3}; SECS=${2:-10}; shift 2 || true
TARGETS=${*:-"rblk nullblk brd rblk-nocopy nullblk-nomem"}
. ./targets.sh

one() { # target engine rw qd pass
    sudo cyclictest -m -p 99 -t 1 -a 0 -i 1000 -q -D $((SECS + 3)) \
        > /tmp/ct.$$ 2>&1 &
    CT=$!
    sudo taskset -c 1 fio --name=b --filename=$DEV --rw=$3 --bs=4k \
        --direct=1 --ioengine=$2 --iodepth=$4 --time_based \
        --ramp_time=2 --runtime=$SECS --lat_percentiles=1 \
        --output-format=json |
        python3 -c "
import json, sys
j = json.load(sys.stdin)['jobs'][0]
d = j['read'] if j['read']['io_bytes'] else j['write']
p = d['lat_ns']['percentile']
print('%.0f %.2f %.2f' % (d['iops'], p['50.000000'] / 1e3,
                          p['99.000000'] / 1e3), end=' ')" > /tmp/r.$$
    wait $CT
    MAX=$(grep -o "Max: *[0-9]*" /tmp/ct.$$ | awk "{print \$2}")
    printf "%-14s %-8s %-9s %2s %s %s %s\n" $1 $2 $3 $4 $5 \
        "$(cat /tmp/r.$$)" "$MAX"
}
echo "# $(hostname) $(uname -r) $(date -u +%F) fio $(fio --version)"
echo "# target engine rw qd pass iops lat_p50_us lat_p99_us cyclictest_max_us"
# PASS0=n numbers the passes from n+1, for runs split into batches.
for pass in $(seq $((${PASS0:-0} + 1)) $((${PASS0:-0} + PASSES))); do
    for t in $TARGETS; do
        setup $t
        for e in io_uring libaio; do
            for rw in randread randwrite; do
                for qd in 1 32; do one $t $e $rw $qd $pass; done
            done
        done
    done
done
unload
rm -f /tmp/ct.$$ /tmp/r.$$
