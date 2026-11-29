#!/bin/sh
# Ubuntu's rustfmt-1.91 package has no /usr/bin/rustfmt-1.91: the tools of
# each toolchain live in /usr/lib/rust-1.91/bin. Show both spellings.
cd "$(dirname "$0")/../probe/hello"
echo "\$ dpkg -L rustfmt-1.91 rust-1.91-clippy | grep bin/"
dpkg -L rustfmt-1.91 rust-1.91-clippy | grep bin/
echo "\$ rustfmt-1.91 --check rust_hello.rs"
rustfmt-1.91 --check rust_hello.rs 2>&1 || echo "exit $?"
B=/usr/lib/rust-1.91/bin
echo "\$ $B/rustfmt --check --edition 2021 rust_hello.rs"
$B/rustfmt --check --edition 2021 rust_hello.rs && echo "exit 0"
