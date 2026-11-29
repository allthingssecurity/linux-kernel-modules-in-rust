#!/bin/sh
# The compilers this kernel was built with, next to the ones on the PATH.
# A module must be built by the same rustc, to the commit.
C=/boot/config-$(uname -r)
grep -E "^CONFIG_(CC|RUSTC|BINDGEN)_VERSION_TEXT=" "$C"
grep -E "^CONFIG_(RUSTC|BINDGEN)_VERSION=|^CONFIG_RUSTC_LLVM_VERSION=" "$C"
echo "gcc:         $(gcc --version | head -1)"
echo "rustc-1.91:  $(rustc-1.91 --version)"
echo "rustc:       $(rustc --version) ($(readlink -f "$(which rustc)"))"
echo "bindgen-0.65: $(bindgen-0.65 --version)"
