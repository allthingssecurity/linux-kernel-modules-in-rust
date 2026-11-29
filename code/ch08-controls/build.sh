#!/bin/sh
# Build chapter 8: rlog8 and the tool rlogctl.
set -e
cd "$(dirname "$0")"
make -C rlog
(cd tools && cargo-1.91 build --release -q)
ls -l rlog/rlog8.ko tools/target/release/rlogctl
