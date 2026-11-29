#!/bin/sh
# Build chapter 3's two modules: the Rust one and its C twin.
set -e
cd "$(dirname "$0")"
for m in hello hello_c; do
  make -C $m clean >/dev/null
  make -C $m 2>&1
done
