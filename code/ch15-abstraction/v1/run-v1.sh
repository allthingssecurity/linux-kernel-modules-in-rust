#!/bin/sh
# The first version of module_notifier.rs: build it exactly as written
# (original/, it fails), then run chainstop, which uses the same version
# with only the compiler's complaints fixed, to show the bug in it.
cd "$(dirname "$0")" || exit 1
OUT=$HOME/results; mkdir -p "$OUT"
HDR="# knest2 (n2-standard-4), test kernel 7.0 in vng $(vng --version |
  cut -d' ' -f2), 2 vCPUs, 2 GB; $(date -u +%Y-%m-%d)"
{ echo "$HDR"; echo "\$ make -C original"; make -s -C original 2>&1 |
  grep -v -E "^make|die__"; } > "$OUT/ch15-v1-build.txt"
make -s -C . > "$OUT/ch15-v1-fixed-build.txt" 2>&1 || {
  cat "$OUT/ch15-v1-fixed-build.txt"; exit 1; }
make -s -C ../../ch14-debug/ring
{ echo "$HDR"; ../../ch14-debug/vm.sh ../ch15-abstraction/guest/chainstop.sh \
  2>&1 | cat; } > "$OUT/ch15-chainstop.txt"
cat "$OUT/ch15-v1-build.txt" "$OUT/ch15-chainstop.txt"
