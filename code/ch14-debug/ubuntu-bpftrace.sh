#!/bin/sh
# bpftrace on a Rust module on Ubuntu's own kernel (a kmod VM), for
# comparison with the test kernel. Run under the VM lock.
set -e
cd "$(dirname "$0")"
K=/lib/modules/$(uname -r)/build
R=/usr/lib/rust-1.91/bin
make -s -C "$K" M="$PWD/uaf-c" MODS=uafc_arc.o CC=x86_64-linux-gnu-gcc-13 \
  RUSTC=$R/rustc RUSTFMT=$R/rustfmt BINDGEN=bindgen-0.65 modules 2>&1 |
  grep -v die__ || true
uname -r
sudo insmod uaf-c/uafc_arc.ko
S=$(grep "\[uafc_arc\]" /proc/kallsyms | awk '{print $3}' | grep -v __pfx)
RUST=$(echo "$S" | grep "^_RNvXs.*UafFile.*MiscDevice9read_iter$")
TRAMP=$(echo "$S" | grep "MiscdeviceVTable.*UafFile.*read_iter")
echo "ftrace sees $(sudo grep -c "\[uafc_arc\]" \
  /sys/kernel/tracing/available_filter_functions) uafc_arc functions"
sudo bpftrace -e "
kprobe:$RUST { @rust_calls = count(); }
kretprobe:$TRAMP { @bytes = lhist(retval, 0, 64, 16); }
" -c '/bin/sh -c "for i in 1 2 3; do cat /dev/uafc_arc > /dev/null; done"' || true
sudo rmmod uafc_arc
make -s -C "$K" M="$PWD/uaf-c" clean
