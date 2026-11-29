# rlog: design

rlog is a flight recorder. Programs write short text records to `/dev/rlog`; the module keeps the newest
`RECORDS` of them in a ring in kernel memory; readers drain them. This file fixes the format and the semantics so
that later chapters (8: controls, 9: lifetimes and unload, 16: cost) can extend rlog without breaking its users.

## Versions and names

| Chapter | Module | Folder | Adds |
|---|---|---|---|
| 5 | `rlog5` | code/ch05-chardev/rlog/ | misc device, write = one record, read = drain one record |
| 5 | `rlog5_c` | code/ch05-chardev/rlog_c/ | the C twin of rlog5 (classic `.read`/`.write`) |
| 6 | `rlog6` | code/ch06-locks/rlog/ | `Arc<Shared>` instead of a static, Mutex or SpinLock (build flag), per-file stats under the ring's lock (`LockedBy`), `/proc/PID/fdinfo` |
| 7 | `rlog7` | code/ch07-sleep/rlog/ | blocking reads (`CondVar`), `O_NONBLOCK`, signals, follow mode, a periodic stats timer (`HrTimer`) |
| 8 | `rlog8` | code/ch08-controls/rlog/ | module parameters `records` (slots, 1 to 4096) and `period` (stats timer, 0 for none), a ring limit, ioctls `RLOG_IOC_STATS`, `RLOG_IOC_CLEAR`, `RLOG_IOC_SET_LIMIT` (`rlog_uapi.rs`, tool `rlogctl`), three debugfs files in `/sys/kernel/debug/rlog8/` (counters, a non-draining dump), the sysfs attribute `/sys/class/misc/rlog/limit` written against the bindings |
| 9 | `rlog9` | code/ch09-lifetimes/rlog/ | rlog8 with its lifetimes fixed: the misc device is registered with a copy of the crate's `file_operations` that sets `owner`, so an open `/dev/rlog` holds the module (`make MODGET=1`: the `try_module_get` workaround instead); every step of unloading prints a line |

Every version is a full copy that stands alone. The device node is always `/dev/rlog` (misc device, dynamic minor;
on kmod2 it was 10:263). Only one rlog module can be loaded at a time, because they all register the name `rlog`.
The 7.0 kernel crate's `MiscDeviceOptions` has only a name (no `mode`), so the node is `crw------- root root`;
the run scripts `chmod 0666` it after loading.

## Constants (ring.rs)

| Name | Value | Meaning |
|---|---|---|
| `RECORDS` | 128 | slots in the ring; a power of two is not required |
| `MAX_PAYLOAD` | 256 | largest payload in bytes, after one trailing newline is removed |
| `LINE_MAX` | 320 | largest line one read returns (header at most 63 bytes, payload, newline) |

The slots are one `KVVec<Record>` of 128 records (about 35 KiB), allocated when the module loads. They are
constants in chapters 5 to 7. A chapter that makes them module parameters only needs to change `Ring::alloc` and
the modulo in `push`/`peek` (the code already uses `slots.len()`, not the constant).

## Record

In memory (ring.rs, `struct Record`): `seq: u64`, `time_ns: i64`, `pid: i32`, `len: u16`, `data: [u8; 256]`.

- `seq`: counts every record ever written since the module was loaded, starting at 0. It never repeats, so a reader
  sees overwritten records as a gap in the numbers.
- `time_ns`: `CLOCK_REALTIME` in nanoseconds when the write was accepted (`RealTime::ktime_get()`). Wall-clock time,
  because people correlate a flight recorder with other logs; it can jump when the clock is set, and `seq` is the
  order.
- `pid`: the writer's process ID (`tgid`) as seen from the writer's PID namespace.
- `data`: the payload bytes, stored as written (no escaping).

## Writes

- One `write(2)` (or one `writev(2)`, however many segments) is one record. The return value is the full count.
- One trailing `\n` is removed, so `echo text > /dev/rlog` stores `text`.
- A write longer than `MAX_PAYLOAD` + 1 bytes, or longer than `MAX_PAYLOAD` after the newline is removed, fails
  with `EINVAL` and stores nothing (as `/dev/kmsg` does; Android's logger truncated instead).
- A write of 0 bytes stores nothing and returns 0. A write of just `\n` stores an empty record.
- A fault while copying from the user buffer fails with `EFAULT` and stores nothing.
- Writes never block. When the ring is full, the oldest record is overwritten and `overwritten` is incremented.

## Reads

- Every read returns exactly one record as one line of text:

  ```
  <seq> <sec>.<nsec, 9 digits> <pid> <payload>\n
  0 1795916678.591262010 4856 first record
  ```

- Reads drain: the record returned is removed from the ring. Two readers share the records between them; each
  record goes to one reader. (Android's logger and `/dev/kmsg` gave every reader its own position instead; see
  "Extensions" below.)
- No partial records. If the read buffer is smaller than the line, the read fails with `EINVAL` and the record
  stays in the ring (as in `/dev/kmsg` and Android's logger).
- Empty ring: rlog5 and rlog6 return 0 (end of file), so `cat /dev/rlog` dumps and exits. rlog7 blocks until a
  record arrives, or fails with `EAGAIN` if the file has `O_NONBLOCK`. A signal ends the wait with `-ERESTARTSYS`
  (the program sees `EINTR`, or the read is restarted when the handler has `SA_RESTART`).
- Faults while copying to the user buffer: the read fails with `EFAULT`. Some bytes of the line may already be in
  the buffer (we saw the first 16 bytes land before the hole).
  - rlog5 holds its mutex across the copy, so the record stays in the ring.
  - rlog6 and rlog7 take the record out under the lock and copy after unlocking (required for the SpinLock build,
    which may not sleep in a page fault), so a faulting read loses that record. The count is kept per file.
- The file position is not used; `lseek` fails with `ESPIPE` (the 7.0 misc device has no `llseek`).

## Per-open state (rlog6, rlog7)

Each open file holds an `Arc<Shared>` (the ring stays alive while any file has it open) and per-file counters
`writes`, `reads`, `lost` (read faults) protected by the ring's lock through `LockedBy`. They appear in
`/proc/PID/fdinfo/FD` as `rlog_writes:`, `rlog_reads:`, `rlog_lost:`, and in rlog7 also `rlog_interrupted:` (waits ended by a signal).

## Known gaps, for the chapters that come later

- **Module unload with an open file (chapter 9).** The 7.0 kernel crate's `MiscdeviceVTable` builds its
  `file_operations` constant with `..pin_init::zeroed()` (rust/kernel/miscdevice.rs, line 422 at v7.0), so
  `owner` is NULL and an open `/dev/rlog` takes no reference on the module: with a file open, `lsmod` shows
  `rlog5 ... 0` while the C twin (`.owner = THIS_MODULE`) shows `rlog5_c ... 1` (results/raw/ch05-run.txt).
  I did not try `rmmod` with a file open or with a reader asleep in rlog7; chapter 9 tests that in virtme-ng.
  What each version does at unload: rlog5's `Drop` frees the ring before the registration is dropped (a file still
  open would find an empty ring). rlog6 and rlog7 drop only the module's `Arc<Shared>`; open files keep `Shared`
  alive. rlog7 drops its `ArcHrTimerHandle` (cancels and waits for the timer) before the registration. Readers
  asleep in rlog7's `CondVar` are not woken by unloading.
- **Registration data.** On 7.0 `open` cannot reach driver data through the registration, hence the `global_lock!`
  statics. Upstream added registration data to `MiscDevice` for 7.4 (commit ba9d2c7ea7f8,
  research/notes-ch15.md); it does not exist on our kernel.
- **No `poll` (chapter 7, maybe 15).** The 7.0 `MiscDevice` trait has no `poll` method, so `poll`/`select` report
  `/dev/rlog` as always readable and `epoll_ctl` refuses it with `EPERM` (results/raw/ch07-run.txt).
- **No non-destructive readers yet (chapter 8, if wanted).** A per-file cursor (`seq` of the next record to show)
  would give `/dev/kmsg` semantics: every reader sees every record, gaps are visible through `seq`. An ioctl could
  switch a file to that mode, or reset the ring (Android's logger had `LOGGER_FLUSH_LOG`).
- **O_NONBLOCK.** rlog7 tests `ki_filp->f_flags & O_NONBLOCK` in an `unsafe` block, because `Kiocb` exposes no
  flags and the bindings lack `IOCB_NOWAIT`. io_uring's non-blocking attempts (IOCB_NOWAIT) are not honoured.
- **Controls (chapter 8).** Candidates: `RECORDS` and `MAX_PAYLOAD` as parameters, the stats period of rlog7's timer
  (a constant, 5 s), counters (`written`, `overwritten`, per-file counters) in sysfs or debugfs.
- **Cost (chapter 16).** rlog5 and rlog5_c do the same work under one mutex; rlog5.ko has 8,550 bytes of text,
  rlog5_c.ko 4,545 (`size`, results/raw/ch05-run.txt). ch06's writes/s numbers are in results/raw/ch06-bench.txt
  (rlog6, 64-byte records, kmod2: 1 writer 871,866/s with the Mutex, 865,548/s with the SpinLock, against 1,051,134/s
  for /dev/null; 2 writers about 1.17 M/s for both). perf (results/raw/ch06-perf.txt) shows `memset_orig` at 1.6 to
  2.2 percent of samples: the zeroed 257-byte stack buffer and `Record::EMPTY`. Chapter 16 found that the C twin
  zeroes the same objects (Ubuntu sets CONFIG_INIT_STACK_ALL_ZERO=y; gcc inlines it as rep stos). Chapter 16 also
  wrote rlog6_c, the C twin of rlog6.
