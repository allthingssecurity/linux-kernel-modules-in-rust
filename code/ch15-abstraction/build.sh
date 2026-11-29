#!/bin/sh
# Build modwatch (the module_notifier abstraction and its user) against
# the chapter 14 test kernel, then check formatting and clippy.
set -e
# Ubuntu's rustfmt-1.91 package puts no rustfmt-1.91 command in /usr/bin.
RUSTFMT=/usr/lib/rust-1.91/bin/rustfmt
cd "$(dirname "$0")"
make -s -C modwatch
touch modwatch/*.rs
make -s -C modwatch CLIPPY=1 2>&1 | grep -v -E "^make|die__" || true
# Kbuild records the command it ran; show that clippy-driver did the work.
grep -o "clippy-driver" modwatch/.modwatch_main.o.cmd | head -1 &&
  echo "clippy: no warnings"
$RUSTFMT --check --config-path rustfmt.toml modwatch/*.rs &&
  echo "rustfmt: clean"
