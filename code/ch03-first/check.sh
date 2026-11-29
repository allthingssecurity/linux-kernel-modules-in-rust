#!/bin/sh
# The kernel's style checks for ch03_hello: rustfmt, then a build with
# clippy as the compiler driver (CLIPPY=1).
set -e
cd "$(dirname "$0")/hello"
B=/usr/lib/rust-1.91/bin
$B/rustfmt --check --edition 2021 ch03_hello.rs && echo "rustfmt: clean"
make clean >/dev/null
make CLIPPY=1 2>&1 | grep -E "CLIPPY|warning|error" || true
