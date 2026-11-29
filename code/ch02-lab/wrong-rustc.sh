#!/bin/sh
# Build the probe with a rustc other than the kernel's. $1 names it
# (default: plain rustc, which is Ubuntu 24.04's 1.75).
R=${1:-rustc}
echo "kernel: $(grep RUSTC_VERSION_TEXT /boot/config-$(uname -r))"
echo "using:  $($R --version)"
cd "$(dirname "$0")/../probe/hello"
make clean >/dev/null 2>&1 || true
make -C /lib/modules/$(uname -r)/build M=$PWD RUSTC=$R \
  BINDGEN=bindgen-0.65 modules 2>&1 || echo "make failed: $?"
make clean >/dev/null 2>&1 || true
