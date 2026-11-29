#!/bin/sh
# Build and run modwatch on Ubuntu's own 7.0.0-44-generic, out of tree, with
# the toolchain that kernel was built with (gcc 13 for the C helper).
# Run on a kmod VM, under the VM lock.
set -e
cd "$(dirname "$0")"
K=/lib/modules/$(uname -r)/build
R=/usr/lib/rust-1.91/bin
make -s -C "$K" M="$PWD/modwatch" CC=x86_64-linux-gnu-gcc-13 \
  RUSTC=$R/rustc RUSTFMT=$R/rustfmt BINDGEN=bindgen-0.65 modules 2>&1 |
  grep -v die__ || true
uname -r
sudo dmesg -C
sudo insmod modwatch/modwatch.ko
sudo modprobe dummy && sudo modprobe -r dummy
sudo rmmod modwatch
sudo dmesg | grep modwatch
make -s -C "$K" M="$PWD/modwatch" clean
