#!/bin/sh
# Where the time goes: 4 KiB random reads at queue depth 1 through
# io_uring on CPU 1, and perf sampling CPU 1 for 5 seconds in the middle.
# E2 VMs expose no hardware counters, so perf samples on a timer: time
# spent with interrupts off is charged to where they are turned back on.
# Usage: ./perf.sh [targets...]
set -e
cd "$(dirname "$0")"
. ./targets.sh
TARGETS=${*:-"rblk nullblk brd rblk-nocopy nullblk-nomem"}
echo "# $(hostname) $(uname -r) $(date -u +%F) $(perf --version)"
for t in $TARGETS; do
    setup $t
    sudo taskset -c 1 fio --name=p --filename=$DEV --rw=randread --bs=4k \
        --direct=1 --ioengine=io_uring --iodepth=1 --time_based \
        --runtime=12 --output-format=json --output=/tmp/perf-fio.json &
    FIO=$!
    sleep 4
    sudo perf record -q -C 1 -o /tmp/perf.data -- sleep 5
    wait $FIO
    IOPS=$(python3 -c "import json; print('%.0f' % json.load(open(
        '/tmp/perf-fio.json'))['jobs'][0]['read']['iops'])")
    echo "== $t: $IOPS IOPS"
    sudo perf report -i /tmp/perf.data --stdio --sort dso \
        --percent-limit 0.1 2>/dev/null | grep -E "^ +[0-9]"
    sudo perf report -i /tmp/perf.data --stdio --sort sym \
        --percent-limit 1 2>/dev/null | grep -E "^ +[0-9]" | cut -c1-110
    echo "-- the drivers' own functions (null_*, brd_*, Rust _RN*):"
    sudo perf report -i /tmp/perf.data --stdio --sort dso,sym \
        --percent-limit 0.05 2>/dev/null |
        grep -E " (null_|brd_|_RN)" | cut -c1-110
done
unload
sudo rm -f /tmp/perf.data /tmp/perf-fio.json
