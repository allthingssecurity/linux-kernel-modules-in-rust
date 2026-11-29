# War stories, chapter 16 (kmod2, 7.0.0-44-generic, 2026-11-29)

## The C twin's global collided with a kernel header (chapter 16)

rlog6_c's first build failed. I had named the mutex that guards the device pointer `device_lock`, the obvious C
spelling of rlog6's `DEVICE` lock:

```
rlog6_c.c:51:21: error: 'device_lock' redeclared as different kind of symbol
   51 | static DEFINE_MUTEX(device_lock);
      |                     ^~~~~~~~~~~
.../include/linux/device.h:993:20: note: previous definition of 'device_lock' with type 'void(struct device *)'
  993 | static inline void device_lock(struct device *dev)
```

Cause: `linux/miscdevice.h` includes `linux/device.h`, which defines `static inline void device_lock(struct device
*dev)`. C has one namespace for every identifier in a translation unit, headers included, so a module's private
global can collide with any function in any header it pulls in, today or after a kernel update. Fix: rename to
`rlog_device_lock` (and `rlog_device`). The Rust module's `DEVICE` lives in its own crate's namespace and cannot
collide with anything in `kernel::` or `bindings::`.

## Chapter 6's memset guess was half right (chapter 16)

Chapter 6 attributed `memset_orig` (1.6 to 2.2% of samples) to Rust zeroing its stack buffers, and noted that "the C
twin's buffer is not initialized". The disassembly (results/raw/ch16-disasm.txt) shows both modules zero both
buffers: rlog6 calls `memset` for 0x101 and 0x118 bytes (the `[0u8; 257]` buffer and `Record::EMPTY`), and rlog6_c
zeroes the same two objects with inline `rep stos`, because Ubuntu builds C with `CONFIG_INIT_STACK_ALL_ZERO=y`
(`-ftrivial-auto-var-init=zero`) and the twin's record is `= {}`. The difference is where the zeroing shows up in a
profile: as a call to `memset` (a symbol of its own) in Rust, inside `rlog_write_iter` in C.

## GitHub refused, cdn.kernel.org didn't (chapter 16)

Fetching `init/Kconfig` and `rust/helpers/helpers.c` at v7.1 from raw.githubusercontent.com returned HTTP 429 and
then hung. The 8 MB `patch-7.1.xz` from cdn.kernel.org, grepped on kmod2, had every hunk needed
(results/raw/ch16-inline-helpers.txt).
