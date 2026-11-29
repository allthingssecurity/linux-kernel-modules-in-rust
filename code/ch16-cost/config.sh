#!/bin/sh
# Chapter 16: the build options behind the comparison. Rust flags from the
# kernel's own Makefile, and the config options that change C's code
# (stack zeroing, register zeroing, usercopy checks) or Rust's (overflow
# checks, debug assertions), plus LTO.
K=/lib/modules/$(uname -r)/build
echo "== Rust code generation flags in the headers' Makefile"
grep -n -E "Copt-level|Cdebug-assertions|Coverflow-checks|Clto|embed-bitcode" \
  $K/Makefile | sed 's/^/  /'
echo "== config"
grep -E "^(# )?CONFIG_(CC_IS_GCC|CC_IS_CLANG|CC_OPTIMIZE_FOR_[A-Z]*|LTO_[A-Z]*|RUST_OVERFLOW_CHECKS|RUST_DEBUG_ASSERTIONS|INIT_STACK_[A-Z_]*|ZERO_CALL_USED_REGS|FORTIFY_SOURCE|HARDENED_USERCOPY|STACKPROTECTOR[A-Z_]*|UBSAN_BOUNDS|UNINLINE_SPIN_UNLOCK|INLINE_SPIN_LOCK|DEBUG_LOCK_ALLOC|FUNCTION_TRACER|DYNAMIC_FTRACE|KPROBE_EVENTS_ON_NOTRACE|CALL_PADDING|FUNCTION_PADDING_BYTES)[ =]" \
  /boot/config-$(uname -r)
