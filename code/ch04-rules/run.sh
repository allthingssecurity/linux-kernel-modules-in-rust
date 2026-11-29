#!/bin/sh
# Build chapter 4's modules and run each rule's demo, except the panic
# (panic.sh, which can take the VM down).
set -e
cd "$(dirname "$0")"
sh build.sh >/dev/null
L="sh load.sh"
echo "== allocation"
$L alloc/ch04_alloc.ko mib=4
$L alloc/ch04_alloc.ko mib=8
$L alloc/ch04_alloc.ko mib=8 kv=1
$L alloc/ch04_alloc.ko mib=1048576 kv=1
echo "== error codes"
for e in 0 22 19 16 12 524 5000; do $L errno/ch04_errno.ko err=$e; done
for r in -22 1; do $L errno_c/ch04_errno_c.ko ret=$r; done
echo "== strings"
$L cstr/ch04_cstr.ko
echo "== pinning"
$L pin/ch04_pin.ko
echo "== taint now"
sh ../ch02-lab/taint.sh
