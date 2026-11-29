#!/bin/sh
# Inside the test kernel: trace uafc_arc's Rust functions with bpftrace
# while three reads go through the device.
mountpoint -q /sys/kernel/tracing || mount -t tracefs none /sys/kernel/tracing
insmod uaf-c/uafc_arc.ko
echo "== uafc_arc functions in kallsyms"
grep "\[uafc_arc\]" /proc/kallsyms | awk '$2 ~ /[tT]/ {print $3}' |
  grep -v __pfx | grep -E "read_iter|open|release"
echo "== uafc_arc functions ftrace can see"
grep -c "\[uafc_arc\]" /sys/kernel/tracing/available_filter_functions
# bpftrace 0.20 expands wildcards from ftrace's list, which has no Rust
# functions, and has no kprobe:module:function form; use exact names.
RUST=$(grep "\[uafc_arc\]" /proc/kallsyms | awk '{print $3}' |
  grep -v __pfx | grep "^_RNvXs.*UafFile.*MiscDevice9read_iter$")
TRAMP=$(grep "\[uafc_arc\]" /proc/kallsyms | awk '{print $3}' |
  grep -v __pfx | grep "MiscdeviceVTable.*UafFile.*read_iter")
echo "== bpftrace"
bpftrace -e "
kprobe:$RUST { @rust_calls = count(); }
kretprobe:$TRAMP { @bytes = lhist(retval, 0, 64, 16); }
" -c "/bin/sh $PWD/guest/read3.sh"
