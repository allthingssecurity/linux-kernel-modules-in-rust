#!/bin/sh
# Build chapter 5: rlog5 (Rust), its C twin rlog5_c, and the test tools.
set -e
cd "$(dirname "$0")"
make -C rlog
make -C rlog_c
(cd tools && cargo-1.91 build --release -q)
ls -l rlog/rlog5.ko rlog_c/rlog5_c.ko tools/target/release/efault \
  tools/target/release/vecio
