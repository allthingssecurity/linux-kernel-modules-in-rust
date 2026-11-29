#!/bin/sh
# Which installed kernels can load a Rust module? Print the Rust options of
# every kernel config in /boot. CONFIG_RUST=y is the one that matters: the
# other two only say that the toolchain could have built Rust support.
for c in /boot/config-*; do
  echo "== $c"
  grep -E "^CONFIG_(HAVE_RUST|RUST_IS_AVAILABLE|RUST)=|CONFIG_RUST is not" "$c"
  grep -E "RUSTC_VERSION_TEXT|RUST_OVERFLOW_CHECKS" "$c" || true
done
echo "== running: $(uname -r)"
