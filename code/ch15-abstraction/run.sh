#!/bin/sh
# Build modwatch, run it in the test kernel, save the output.
cd "$(dirname "$0")" || exit 1
OUT=$HOME/results; mkdir -p "$OUT"
HDR="# knest2 (n2-standard-4), test kernel 7.0 in vng $(vng --version |
  cut -d' ' -f2), 2 vCPUs, 2 GB; $(date -u +%Y-%m-%d)"
{ echo "$HDR"; echo "\$ ./build.sh"; ./build.sh 2>&1 | grep -v die__; } \
  > "$OUT/ch15-build.txt"
cat "$OUT/ch15-build.txt"
[ -f modwatch/modwatch.ko ] || exit 1
make -s -C ../ch14-debug/ring && make -s -C ../ch14-debug/oops
{ echo "$HDR"; ../ch14-debug/vm.sh ../ch15-abstraction/guest/modwatch.sh \
  2>&1 | cat; } > "$OUT/ch15-modwatch.txt"
{ echo "$HDR"; ./show-bindings.sh; } > "$OUT/ch15-bindings.txt" 2>&1
tail -n +2 "$OUT/ch15-modwatch.txt"
