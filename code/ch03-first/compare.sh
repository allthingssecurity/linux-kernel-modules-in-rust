#!/bin/sh
# Compare the Rust module with its C twin: source lines, .ko size (as built,
# and stripped of debug info), sections, and the symbols each imports.
set -e
cd "$(dirname "$0")"
sh build.sh >/dev/null
R=hello/ch03_hello; C=hello_c/ch03_hello_c
echo "== source lines (all, then without blank and comment lines)"
wc -l $R.rs $C.c
for f in $R.rs $C.c; do
  echo "$f: $(grep -v -E "^\s*(//|/\*|\*|$)" $f | wc -l)"
done
echo "== .ko size"
for k in $R.ko $C.ko; do
  strip --strip-debug -o /tmp/s.ko $k
  echo "$k: $(stat -c %s $k) bytes, $(stat -c %s /tmp/s.ko) stripped"
done
echo "== size (text data bss) of the stripped modules"
for k in $R.ko $C.ko; do strip --strip-debug -o /tmp/s.ko $k; size /tmp/s.ko | tail -1; done
for k in $R.ko $C.ko; do
  echo "== nm -u $k"
  nm -u $k
done
for k in $R.ko $C.ko; do
  echo "== defined symbols in $k (nm --defined-only, text and data)"
  nm --defined-only $k | grep -v -E " [aN] " | wc -l
done
echo "== modprobe --dump-modversions $R.ko"
/sbin/modprobe --dump-modversions $R.ko
