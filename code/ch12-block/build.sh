#!/bin/sh
# Build chapter 12's module and check its formatting. "./build.sh clippy"
# builds it a second time with clippy.
set -e
# Ubuntu's rustc-1.91, rustfmt-1.91 and rust-1.91-clippy put their tools
# here (see rblk/Makefile). rblk/rustfmt.toml narrows lines to 80 columns.
RUSTBIN=/usr/lib/rust-1.91/bin
cd "$(dirname "$0")/rblk"
make
$RUSTBIN/rustfmt --check --edition 2021 rblk.rs
echo "rustfmt: clean"
if [ "$1" = clippy ]; then
    make clean >/dev/null
    make CLIPPY=1
fi
ls -l rblk.ko
