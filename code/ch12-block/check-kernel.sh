#!/bin/sh
# Does the running kernel have what a Rust blk-mq driver needs? An
# out-of-tree module can use only what was compiled into the kernel.
K=$(uname -r)
echo "== $(uname -r): block and Rust options"
grep -E "^CONFIG_(RUST|BLOCK|CONFIGFS_FS)=" /boot/config-$K
grep -E "BLK_DEV_(RUST_NULL|NULL_BLK|RAM)[= ]" \
    /boot/config-$K
L=/usr/src/linux-lib-rust-$K/rust
echo "== kernel crate functions exported for modules (block::mq)"
grep -o "_RN[A-Za-z0-9_]*5block2mq[A-Za-z0-9_]*" \
    $L/exports_kernel_generated.h
echo "== C helpers the abstractions call"
grep -o "rust_helper_blk[a-z_]*" $L/exports_helpers_generated.h
echo "== the same symbols in the running kernel"
sudo grep -c " T _RN.*5block2mq" /proc/kallsyms
