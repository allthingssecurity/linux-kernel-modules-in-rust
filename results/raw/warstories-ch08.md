# War stories, chapter 8 (rlog8, kmod1, 7.0.0-44-generic, 2026-11-29)

## 1. objtool: "falls through to next function" from a modulo

The first build of rlog8 printed:

```
rlog8.o: warning: objtool: _RNvXs0_..._13FormatAdapter...dbg_records...Display3fmt...() falls
through to next function _RNvXs0_..._13FormatAdapter...dbg_stats...Display3fmt...()
```

Cause, proved from the disassembly (`objdump -dr rlog8.ko`): the debugfs callback for `records` inlines
`Ring::for_each`, which computes `seq % n` with `n = slots.len()`. rustc cannot prove `n != 0`, so the function's
last two instructions are calls to `core::slice::index::slice_index_fail` and then
`core::panicking::panic_const::panic_const_rem_by_zero`, both of which never return. objtool decides which calls
never return from a list of Rust symbol patterns (`is_rust_noreturn()` in tools/objtool/check.c). At upstream
7.0.14 that list has `strstr(func->name, "_4core9panicking11panic_const24panic_const_")`: the `24` is the length
prefix of the mangled name, so it matches the 24-character `panic_const_add_overflow` and its siblings but not the
23-character `panic_const_rem_by_zero` or `panic_const_div_by_zero`. objtool therefore thinks the last call
returns and that control runs off the end of the function. The pattern is the same on master (checked 2026-11-29,
raw.githubusercontent.com/torvalds/linux/master/tools/objtool/check.c).

Fix in our code: `if n == 0 { return; }` at the top of `for_each`; the panic call disappears and so does the
warning. The generated code was not wrong; the warning is objtool's gap. Not reported upstream (brief).

## 2. Giving a parameter twice: "File exists"

`insmod rlog8.ko records=8 records=64` fails with `insmod: ERROR: could not insert module rlog/rlog8.ko: File
exists`, and the kernel log blames the value: "rlog8: `64' invalid for parameter `records'". 64 is a valid value.
The kernel crate stores a parameter in a `SetOnce` (rust/kernel/module_param.rs, `set_param`): the second
`populate` fails, and the crate returns `EEXIST`, which the kernel's parameter parser reports as an invalid value.
A C module takes the last value (`param_set_uint` just overwrites).

## 3. `Device::as_raw` is private

To add a sysfs file to the misc device we need its `struct device *`. `MiscDeviceRegistration::device()` returns
`&Device`, but `misc.device().as_raw()` fails with `error[E0624]: method 'as_raw' is private`
(rust/kernel/device.rs:338 in Ubuntu's build tree). We read `(*misc.as_raw()).this_device` instead, one more
`unsafe` block.

## 4. `BStr` has no Display

`writeln!(f, "{}", BStr::from_bytes(data))` fails: "`BStr` doesn't implement `core::fmt::Display`" (only `Debug`,
which quotes and escapes). The debugfs `records` file prints the payload as `&str` when it is UTF-8 and falls
back to `{:?}` otherwise.

## 5. `cat /dev/rlog` in a test script

Since rlog7 a read on an empty ring blocks. My first run.sh ended its debugfs section with `cat /dev/rlog` and
hung until I killed the `cat`. The script now uses `timeout 1 cat`.
