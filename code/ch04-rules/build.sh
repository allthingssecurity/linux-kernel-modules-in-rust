#!/bin/sh
# Build chapter 4's modules. BAD=y builds ch04_pin with --cfg bad, the
# variant that must not compile.
set -e
cd "$(dirname "$0")"
for m in alloc errno errno_c panic cstr pin; do
  make -C $m clean >/dev/null
  make -s -C $m 2>&1 | grep -v -E "^make|Skipping BTF" || true
  ls $m/*.ko
done
