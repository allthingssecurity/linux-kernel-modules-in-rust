#!/bin/sh
# Build chapter 14's modules against the test kernel (build-kernel.sh).
# uafc_borrow, the Rust twin that keeps uafc's design, must fail to build;
# its errors go to uaf-c/borrow-error.txt.
set -e
# Ubuntu's rustfmt-1.91 package puts no rustfmt-1.91 command in /usr/bin.
RUSTFMT=/usr/lib/rust-1.91/bin/rustfmt
cd "$(dirname "$0")"
for m in uaf-c uaf-unsafe lockorder oops; do make -s -C $m; done
make -s -C ring RING_BUG=1 && cp ring/ringtest.ko ring/ringtest-bug.ko
make -s -C ring
if make -s -C uaf-c borrow > uaf-c/borrow-error.txt 2>&1; then
  echo "uafc_borrow compiled, which it must not"; exit 1
fi
sed -n '/^error/,$p' uaf-c/borrow-error.txt | grep -v "^make"
$RUSTFMT --check --config-path rustfmt.toml */*.rs && echo "rustfmt: clean"
