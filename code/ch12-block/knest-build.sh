#!/bin/sh
# Build rblk against chapter 14's 7.0 test kernel tree (Rust, KASAN,
# lockdep, CONFIG_WERROR=y) on the N2 VM, the way that tree was built.
set -e
KDIR=${KDIR:-$HOME/kernel/linux-7.0}
cd "$(dirname "$0")/rblk"
make -C $KDIR M=$PWD LLVM=1 RUSTC=rustc-1.91 BINDGEN=bindgen-0.65 \
    RUSTFMT=/usr/lib/rust-1.91/bin/rustfmt modules
ls -l rblk.ko
