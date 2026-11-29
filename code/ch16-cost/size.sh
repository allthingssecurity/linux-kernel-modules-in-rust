#!/bin/sh
# Chapter 16: code size of every Rust/C pair in the book so far. For each
# module: the .ko as built and without debug information, text/data/bss,
# the sections that make up "text", and the number of functions. For the
# Rust ones: every function with its size, and the bytes per crate the
# code came from (our crate, the kernel crate, core). Run build.sh first.
set -e
cd "$(dirname "$0")"
C=..
T=$(mktemp -d)
PAIRS="$C/ch03-first/hello/ch03_hello.ko $C/ch03-first/hello_c/ch03_hello_c.ko
$C/ch04-rules/errno/ch04_errno.ko $C/ch04-rules/errno_c/ch04_errno_c.ko
$C/ch05-chardev/rlog/rlog5.ko $C/ch05-chardev/rlog_c/rlog5_c.ko
$C/ch06-locks/rlog/rlog6.ko rlog6_c/rlog6_c.ko
rlog6v/ch16_rlog6.ko rlog6v/ch16_rlog6_noovf.ko"
# Functions: text symbols with a size, without the 16-byte __pfx_ padding
# entries. C's init_module and cleanup_module are aliases of the module's
# own init and exit functions and count twice.
funcs() { nm -S --defined-only "$1" |
  awk 'NF == 4 && $3 ~ /^[tT]$/ && $4 !~ /^__pfx_/' | wc -l; }
echo "== summary: module, .ko bytes, stripped bytes, text data bss, functions"
for k in $PAIRS; do
  n=$(basename $k .ko)
  strip --strip-debug -o $T/$n.ko $k
  set -- $(size $T/$n.ko | tail -1)
  printf "%-18s %8d %7d %6d %5d %4d %4d\n" $n $(stat -c %s $k) \
    $(stat -c %s $T/$n.ko) $1 $2 $3 $(funcs $k)
done
for n in rlog6 rlog6_c ch16_rlog6 ch16_rlog6_noovf rlog5 rlog5_c; do
  echo "== sections counted as text, $n (size -A, nonzero, alloc)"
  size -A $T/$n.ko | awk 'NR > 2 && $2 > 0 && $1 != "Total"' |
    grep -v -E "^\.(data|bss|gnu|note|modinfo|comment|BTF)|__versions|\.ref\.data|\.exit\.data|\.init\.data|__param|\.symtab|\.strtab|\.shstrtab|this_module"
done
for n in rlog6 rlog6_c; do
  echo "== functions in $n, largest last (nm --size-sort, demangled)"
  nm -S -t d --size-sort --defined-only -C $T/$n.ko |
    awk '$3 ~ /^[tT]$/' | grep -v " __pfx_" |
    awk '{ printf "%5d ", $2; $1 = $2 = $3 = ""; print }'
done
echo "== bytes of function code in rlog6 by where it came from"
nm -S -t d --defined-only -C $T/rlog6.ko | awk '$3 ~ /^[tT]$/' |
  grep -v " __pfx_" | awk '
  { s = $2 + 0; $1 = $2 = $3 = ""; name = $0
    if (name ~ /^ *<rlog6::|^ *rlog6::/) g = "rlog6 (our code)"
    else if (name ~ /kernel::/) g = "kernel crate, instantiated for us"
    else if (name ~ /core::/) g = "core"
    else g = "C glue (init_module, cleanup_module)"
    b[g] += s; n[g]++ }
  END { for (g in b) printf "%6d bytes in %2d functions: %s\n", b[g], n[g], g }'
echo "== loaded: /sys/module/NAME/coresize (bytes kept after init)"
for k in $PAIRS; do
  n=$(basename $k .ko)
  case $n in ch16_rlog6) continue ;; esac
  sudo insmod $k
  printf "%-18s %6d\n" $n $(cat /sys/module/$n/coresize)
  sudo rmmod $n
done
rm -rf $T
