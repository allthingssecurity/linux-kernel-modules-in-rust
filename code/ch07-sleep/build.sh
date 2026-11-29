#!/bin/sh
# Build chapter 7: rlog7 and the tools rlogcat, intr and pollcheck.
set -e
cd "$(dirname "$0")"
make -C rlog
(cd tools && cargo-1.91 build --release -q)
ls -l rlog/rlog7.ko tools/target/release/rlogcat tools/target/release/intr \
  tools/target/release/pollcheck
