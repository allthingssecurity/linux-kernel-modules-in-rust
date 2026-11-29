#!/bin/sh
# Ask the 7.0 tree whether this toolchain can build Rust, three ways:
# clang 17 (what bindgen-0.65's package depends on), clang 18 and gcc.
cd "$HOME/kernel/linux-7.0" || exit 1
T="RUSTC=rustc-1.91 BINDGEN=bindgen-0.65"
for cc in LLVM=-17 LLVM=1 CC=gcc; do
  echo "== make $cc $T rustavailable"
  make $cc $T rustavailable 2>&1
done
echo "== versions"
rustc-1.91 --version; bindgen-0.65 --version
clang --version | head -1; clang-17 --version | head -1
gcc --version | head -1
