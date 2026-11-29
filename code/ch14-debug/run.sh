#!/bin/sh
# Run chapter 14's experiments, each in a fresh boot of the test kernel,
# and save what they print to ~/results/ch14-*.txt.
cd "$(dirname "$0")" || exit 1
./build.sh || exit 1
OUT=$HOME/results; mkdir -p "$OUT"
K=$HOME/kernel/linux-7.0
HDR="# knest2 (n2-standard-4), test kernel 7.0 in vng $(vng --version |
  cut -d' ' -f2), 2 vCPUs, 2 GB; $(date -u +%Y-%m-%d)"
want() { [ -z "$ONLY" ] || echo " $ONLY " | grep -q " $1 "; }
run() { # name, guest command; ONLY="a b" ./run.sh runs only those
  want "$1" || return 0
  # vng's console output goes through cat: QEMU truncates a file it is
  # given as stdout, which would wipe the header.
  { echo "$HDR"; echo "\$ $2"; ./vm.sh "$2" 2>&1 | cat; } > "$OUT/ch14-$1.txt"
  echo "ch14-$1.txt: $(wc -l < "$OUT/ch14-$1.txt") lines"
}
run doctests guest/doctests.sh
run kunit-ring guest/kunit-ring.sh
run uaf-c-kasan "guest/kasan.sh uaf-c/uafc.ko /dev/uafc"
run uaf-unsafe-kasan "guest/kasan.sh uaf-unsafe/uafc_unsafe.ko /dev/uafc_unsafe"
run uaf-arc "guest/kasan.sh uaf-c/uafc_arc.ko /dev/uafc_arc"
run lockdep guest/lockdep.sh
run oops guest/oops.sh
run bpftrace guest/bpftrace.sh
# Decode the oops against vmlinux and the module's debug info.
want oops && grep -E "^\[" "$OUT/ch14-oops.txt" | sed 's/^\[ *[0-9.]*\] //' |
  "$K/scripts/decode_stacktrace.sh" "$K/vmlinux" "$K" "$PWD/oops" \
  > "$OUT/ch14-oops-decoded.txt" 2>&1
want oops && { echo "$HDR"; oops/lines.sh; } > "$OUT/ch14-oops-lines.txt" 2>&1
# gdb on the guest: stop in uafc_arc's read_iter and print a Rust struct.
want gdb && { echo "$HDR"; ./gdb.sh 2>&1 | grep -v "^warning: Section"; } \
  > "$OUT/ch14-gdb.txt"
