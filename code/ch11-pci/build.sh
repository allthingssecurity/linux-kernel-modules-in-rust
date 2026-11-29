#!/bin/sh
# Build the five steps of chapter 11's edu driver (ch11_edu1 .. 5).
# knest1 runs the -gcp kernel, so we build for the generic one we boot.
set -e
cd "$(dirname "$0")"
KVER=${KVER:-7.0.0-44-generic}
# The kernel formats to 100 columns; the book checks 80, so listings fit.
RUSTFMT=${RUSTFMT:-/usr/lib/rust-1.91/bin/rustfmt}
for n in 1 2 3 4 5; do
  make -s -C edu$n KVER="$KVER"
  "$RUSTFMT" --check --edition 2021 --config max_width=80 edu$n/*.rs
done
ls -l edu*/*.ko
