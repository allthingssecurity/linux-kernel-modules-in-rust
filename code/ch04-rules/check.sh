#!/bin/sh
# rustfmt and clippy over chapter 4's Rust modules.
cd "$(dirname "$0")"
B=/usr/lib/rust-1.91/bin
for f in */ch04_*.rs; do
  $B/rustfmt --check --edition 2021 $f && echo "rustfmt: $f clean"
done
for m in alloc errno panic cstr pin; do
  make -s -C $m clean
  make -s -C $m CLIPPY=1 2>&1 | grep -v -E "^make|Skipping BTF" || true
done
