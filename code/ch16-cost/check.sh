#!/bin/sh
# Chapter 16: rustfmt and clippy on the chapter's own Rust module.
set -e
cd "$(dirname "$0")"
/usr/lib/rust-1.91/bin/rustfmt --check --edition 2021 cross/ch16_cross.rs &&
  echo "rustfmt: clean"
make -C cross clean >/dev/null
make -C cross CLIPPY=1 2>&1 | grep -v -e Entering -e Leaving -e "^make"
