#!/bin/sh
# Why does a kprobe on a Rust function fail? Ask the tracing layer
# directly on Ubuntu's kernel (a kmod VM) and print its error log.
cd "$(dirname "$0")" || exit 1
K=/lib/modules/$(uname -r)/build
R=/usr/lib/rust-1.91/bin
T=/sys/kernel/tracing
make -s -C "$K" M="$PWD/uaf-c" MODS=uafc_arc.o CC=x86_64-linux-gnu-gcc-13 \
  RUSTC=$R/rustc RUSTFMT=$R/rustfmt BINDGEN=bindgen-0.65 modules 2>&1 |
  grep -v -E "die__|BTF"
sudo insmod uaf-c/uafc_arc.ko
sudo sh -c "echo > $T/error_log"
for f in $(grep "\[uafc_arc\]" /proc/kallsyms | awk '{print $3}' |
    grep -v __pfx | grep read_iter); do
  for kind in p r; do
    echo "== $kind:rk $f"
    sudo sh -c "echo '$kind:rk $f' >> $T/kprobe_events" && echo ok &&
      sudo sh -c "echo '-:rk' >> $T/kprobe_events"
  done
done
F=$(grep "\[uafc_arc\]" /proc/kallsyms | awk '{print $3}' |
  grep -v __pfx | grep "^_RNvXs.*MiscDevice9read_iter$")
A=$(sudo grep " $F" /proc/kallsyms | awk '{print $1}')
for spec in "uafc_arc:$F" "0x$A"; do
  echo "== p:rk $spec"
  sudo sh -c "echo 'p:rk $spec' >> $T/kprobe_events" && echo ok &&
    sudo sh -c "echo '-:rk' >> $T/kprobe_events"
done
echo "== p:ck misc_open (a C function, for comparison)"
sudo sh -c "echo 'p:ck misc_open' >> $T/kprobe_events" && echo ok &&
  sudo sh -c "echo '-:ck' >> $T/kprobe_events"
echo "== error_log"; sudo cat $T/error_log
sudo rmmod uafc_arc
make -s -C "$K" M="$PWD/uaf-c" clean
