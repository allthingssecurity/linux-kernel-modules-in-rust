// SPDX-License-Identifier: GPL-2.0
//! rlog8: rlog with a control plane. Module parameters size the ring and
//! the stats timer at load time; an ioctl clears the ring, reads its
//! counters and sets how many records it keeps; debugfs shows the counters
//! and the records without draining them; and one sysfs attribute, written
//! against the raw bindings because 7.0's kernel crate has no sysfs API.

use core::fmt::Write;
use kernel::{
    bindings,
    debugfs::Scope,
    fs::{file::flags, File, Kiocb},
    ioctl::_IOC_SIZE,
    iov::{IovIterDest, IovIterSource},
    miscdevice::{MiscDevice, MiscDeviceOptions, MiscDeviceRegistration},
    new_condvar, new_mutex,
    prelude::*,
    seq_file::{seq_print, SeqFile},
    str::{parse_int::ParseInt, BStr, Formatter},
    sync::{
        atomic::{Atomic, Relaxed},
        Arc, ArcBorrow, CondVar, LockedBy, Mutex,
    },
    time::{
        hrtimer::{
            ArcHrTimerHandle, HrTimer, HrTimerCallback, HrTimerCallbackContext,
            HrTimerPointer, HrTimerRestart, RelativeSoftMode,
        },
        ClockSource, Delta, Monotonic, RealTime,
    },
    uaccess::{UserPtr, UserSlice, UserSliceReader},
};

mod ring;
mod rlog_uapi;
use ring::{Record, Ring, LINE_MAX, MAX_PAYLOAD, RECORDS_MAX};
use rlog_uapi::{
    RlogStats, RLOG_IOC_CLEAR, RLOG_IOC_SET_LIMIT, RLOG_IOC_STATS,
};

module! {
    type: Rlog,
    name: "rlog8",
    authors: ["kmod-book"],
    description: "rlog v4: controls",
    license: "GPL",
    params: {
        records: u32 {
            default: 128,
            description: "Slots in the ring, 1 to 4096 (read once, at load)",
        },
        period: u32 {
            default: 5,
            description: "Seconds between stats lines, 0 for none",
        },
    },
}

#[pin_data]
struct Shared {
    #[pin]
    ring: Mutex<Ring>,
    #[pin]
    readable: CondVar,
    #[pin]
    timer: HrTimer<Shared>,
    period: Delta,
    writes: Atomic<u64>,
    sleepers: Atomic<i32>,
    reported: Atomic<u64>,
}

impl Shared {
    fn stats(&self) -> RlogStats {
        let ring = self.ring.lock();
        RlogStats {
            written: ring.written(),
            overwritten: ring.overwritten,
            cleared: ring.cleared,
            in_ring: ring.len() as u32,
            limit: ring.limit() as u32,
            slots: ring.slots() as u32,
            readers_waiting: self.sleepers.load(Relaxed) as u32,
        }
    }
}

kernel::impl_has_hr_timer! {
    impl HasHrTimer<Self> for Shared {
        mode: RelativeSoftMode<Monotonic>,
        field: self.timer
    }
}

impl HrTimerCallback for Shared {
    type Pointer<'a> = Arc<Self>;

    fn run(
        this: ArcBorrow<'_, Self>,
        mut ctx: HrTimerCallbackContext<'_, Self>,
    ) -> HrTimerRestart {
        let writes = this.writes.load(Relaxed);
        let before = this.reported.xchg(writes, Relaxed);
        if writes != before {
            pr_info!(
                "{} writes in the last {} s, {} readers waiting\n",
                writes - before,
                this.period.as_millis() / 1000,
                this.sleepers.load(Relaxed)
            );
        }
        ctx.forward_now(this.period);
        HrTimerRestart::Restart
    }
}

kernel::sync::global_lock! {
    // SAFETY: Rlog::init calls DEVICE.init() before anything uses it.
    unsafe(uninit) static DEVICE: Mutex<Option<Arc<Shared>>> = None;
}

struct Rlog {
    // Fields drop in this order: timer, debugfs, sysfs, device.
    _timer: Option<ArcHrTimerHandle<Shared>>,
    _debugfs: Pin<KBox<Scope<Arc<Shared>>>>,
    _sysfs: SysfsFile,
    _misc: Pin<KBox<MiscDeviceRegistration<RlogFile>>>,
}

impl kernel::Module for Rlog {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        let records = *module_parameters::records.value() as usize;
        let period = *module_parameters::period.value();
        if records == 0 || records > RECORDS_MAX {
            pr_err!("records={} is not in 1..={}\n", records, RECORDS_MAX);
            return Err(EINVAL);
        }
        if period > 3600 {
            pr_err!("period={} is more than an hour\n", period);
            return Err(EINVAL);
        }
        // SAFETY: init runs once, before the device exists.
        unsafe { DEVICE.init() };
        let mut ring = Ring::new();
        ring.alloc(records)?;
        let shared = Arc::pin_init(
            pin_init!(Shared {
                ring <- new_mutex!(ring, "rlog8_ring"),
                readable <- new_condvar!("rlog8_readable"),
                timer <- HrTimer::new(),
                period: Delta::from_secs(period as i64),
                writes: Atomic::new(0),
                sleepers: Atomic::new(0),
                reported: Atomic::new(0),
            }),
            GFP_KERNEL,
        )?;
        let debugfs = KBox::pin_init(
            Scope::dir(Ok::<_, Error>(shared.clone()), c"rlog8", |s, dir| {
                dir.read_callback_file(c"stats", s, &dbg_stats);
                dir.read_write_callback_file(
                    c"limit",
                    s,
                    &dbg_limit,
                    &dbg_set_limit,
                );
                dir.read_callback_file(c"records", s, &dbg_records);
            }),
            GFP_KERNEL,
        )?;
        *DEVICE.lock() = Some(shared.clone());
        let opts = MiscDeviceOptions { name: c"rlog" };
        let misc =
            KBox::pin_init(MiscDeviceRegistration::register(opts), GFP_KERNEL)
                .inspect_err(|_| drop(DEVICE.lock().take()))?;
        let sysfs = SysfsFile::create(&misc)
            .inspect_err(|_| drop(DEVICE.lock().take()))?;
        let timer = (period > 0).then(|| shared.clone().start(shared.period));
        pr_info!("loaded: {} slots, stats every {} s\n", records, period);
        Ok(Rlog {
            _timer: timer,
            _debugfs: debugfs,
            _sysfs: sysfs,
            _misc: misc,
        })
    }
}

impl Drop for Rlog {
    fn drop(&mut self) {
        if let Some(shared) = DEVICE.lock().take() {
            let s = shared.stats();
            pr_info!(
                "unloading: {} written, {} overwritten, {} cleared\n",
                s.written,
                s.overwritten,
                s.cleared
            );
        }
    }
}

// debugfs: three files in /sys/kernel/debug/rlog8/. The callbacks get the
// `Arc<Shared>` that the scope owns, so they never outlive the ring.

fn dbg_stats(
    s: &Arc<Shared>,
    f: &mut kernel::fmt::Formatter<'_>,
) -> kernel::fmt::Result {
    let st = s.stats();
    writeln!(f, "written:         {}", st.written)?;
    writeln!(f, "overwritten:     {}", st.overwritten)?;
    writeln!(f, "cleared:         {}", st.cleared)?;
    writeln!(f, "in_ring:         {}", st.in_ring)?;
    writeln!(f, "limit:           {}", st.limit)?;
    writeln!(f, "slots:           {}", st.slots)?;
    writeln!(f, "readers_waiting: {}", st.readers_waiting)
}

fn dbg_limit(
    s: &Arc<Shared>,
    f: &mut kernel::fmt::Formatter<'_>,
) -> kernel::fmt::Result {
    writeln!(f, "{}", s.ring.lock().limit())
}

fn dbg_set_limit(s: &Arc<Shared>, r: &mut UserSliceReader) -> Result {
    let mut buf = [0u8; 16];
    let n = r.len();
    if n == 0 || n > buf.len() {
        return Err(EINVAL);
    }
    r.read_slice(&mut buf[..n])?;
    let limit = u32::from_str(BStr::from_bytes(buf[..n].trim_ascii_end()))?;
    s.ring.lock().set_limit(limit as usize)
}

/// Every record still in the ring, oldest first; nothing is drained.
fn dbg_records(
    s: &Arc<Shared>,
    f: &mut kernel::fmt::Formatter<'_>,
) -> kernel::fmt::Result {
    let ring = s.ring.lock();
    let mut res = Ok(());
    ring.for_each(|rec| {
        res = rec.show(f);
        res.is_ok()
    });
    res
}

// sysfs: /sys/class/misc/rlog/limit, read-only. There is no sysfs
// abstraction in the 7.0 kernel crate, so this is the C API, by hand.

struct DevAttr(bindings::device_attribute);

// SAFETY: the attribute is never written after it is built; sysfs only
// reads it, from any thread.
unsafe impl Sync for DevAttr {}

static LIMIT_ATTR: DevAttr = DevAttr(bindings::device_attribute {
    attr: bindings::attribute {
        name: c"limit".as_ptr().cast(),
        mode: 0o444,
    },
    show: Some(limit_show),
    store: None,
});

/// # Safety
///
/// Called by sysfs with `buf` pointing to a buffer of `PAGE_SIZE` bytes.
unsafe extern "C" fn limit_show(
    _dev: *mut bindings::device,
    _attr: *mut bindings::device_attribute,
    buf: *mut kernel::ffi::c_char,
) -> isize {
    let Some(shared) = DEVICE.lock().clone() else {
        return ENODEV.to_errno() as isize;
    };
    let limit = shared.ring.lock().limit();
    // SAFETY: sysfs hands `show` a zeroed page that only we write to.
    let page = unsafe {
        core::slice::from_raw_parts_mut(
            buf.cast::<u8>(),
            kernel::page::PAGE_SIZE,
        )
    };
    let mut f = Formatter::new(page);
    let _ = writeln!(f, "{}", limit);
    f.bytes_written() as isize
}

/// The attribute file on the misc device; removed on drop.
struct SysfsFile(*mut bindings::device);

// SAFETY: `device_remove_file` may be called from any thread.
unsafe impl Send for SysfsFile {}
// SAFETY: `SysfsFile` has no methods that take `&self`.
unsafe impl Sync for SysfsFile {}

impl SysfsFile {
    fn create(misc: &MiscDeviceRegistration<RlogFile>) -> Result<Self> {
        // `Device::as_raw` is private in 7.0, so take the pointer from the
        // C struct instead.
        // SAFETY: `misc` is registered, so `this_device` is valid.
        let dev = unsafe { (*misc.as_raw()).this_device };
        // SAFETY: `dev` is the registered misc device; `LIMIT_ATTR` is a
        // static, so it outlives the file.
        kernel::error::to_result(unsafe {
            bindings::device_create_file(dev, &LIMIT_ATTR.0)
        })?;
        Ok(SysfsFile(dev))
    }
}

impl Drop for SysfsFile {
    fn drop(&mut self) {
        // SAFETY: `Rlog` drops this field before `_misc`, so the device is
        // still registered; we created the file in `create`.
        unsafe { bindings::device_remove_file(self.0, &LIMIT_ATTR.0) };
    }
}

#[derive(Default)]
struct FileStats {
    writes: u64,
    reads: u64,
    lost: u64,
    interrupted: u64,
}

struct RlogFile {
    shared: Arc<Shared>,
    stats: LockedBy<FileStats, Ring>,
}

/// The kernel crate's `Kiocb` doesn't expose the file's flags (and the
/// bindings lack `IOCB_NOWAIT`), so read `f_flags` from the raw kiocb.
fn nonblocking(kiocb: &Kiocb<'_, KBox<RlogFile>>) -> bool {
    // SAFETY: `Kiocb`'s invariant says the kiocb and its `ki_filp` are valid
    // for this call. `f_flags` may change under fcntl(F_SETFL); C drivers
    // read it the same way, and any value we see is a valid flag word.
    let flags = unsafe { (*(*kiocb.as_raw()).ki_filp).f_flags };
    flags & bindings::O_NONBLOCK != 0
}

/// Commands that change the ring need a file opened for writing.
fn writable(file: &File) -> Result {
    if file.flags() & flags::O_ACCMODE == flags::O_RDONLY {
        return Err(EBADF);
    }
    Ok(())
}

#[vtable]
impl MiscDevice for RlogFile {
    type Ptr = KBox<Self>;

    fn open(
        _file: &File,
        _misc: &MiscDeviceRegistration<Self>,
    ) -> Result<KBox<Self>> {
        let shared = DEVICE.lock().clone().ok_or(ENODEV)?;
        let stats = LockedBy::new(&shared.ring, FileStats::default());
        Ok(KBox::new(RlogFile { shared, stats }, GFP_KERNEL)?)
    }

    fn ioctl(
        me: &RlogFile,
        file: &File,
        cmd: u32,
        arg: usize,
    ) -> Result<isize> {
        // The size is part of the command number, so a program built
        // against a different struct gets ENOTTY, not a short copy.
        let user = UserSlice::new(UserPtr::from_addr(arg), _IOC_SIZE(cmd));
        match cmd {
            RLOG_IOC_STATS => {
                user.writer().write(&me.shared.stats())?;
                Ok(0)
            }
            RLOG_IOC_CLEAR => {
                writable(file)?;
                Ok(me.shared.ring.lock().clear() as isize)
            }
            RLOG_IOC_SET_LIMIT => {
                writable(file)?;
                let limit: u32 = user.reader().read()?;
                me.shared.ring.lock().set_limit(limit as usize)?;
                Ok(0)
            }
            _ => Err(ENOTTY),
        }
    }

    fn write_iter(
        kiocb: Kiocb<'_, KBox<Self>>,
        iov: &mut IovIterSource<'_>,
    ) -> Result<usize> {
        let me = kiocb.file();
        let len = iov.len();
        if len == 0 {
            return Ok(0);
        }
        if len > MAX_PAYLOAD + 1 {
            return Err(EINVAL);
        }
        let mut buf = [0u8; MAX_PAYLOAD + 1];
        if iov.copy_from_iter(&mut buf[..len]) != len {
            return Err(EFAULT);
        }
        let mut payload = &buf[..len];
        if let [rest @ .., b'\n'] = payload {
            payload = rest;
        }
        if payload.len() > MAX_PAYLOAD {
            return Err(EINVAL);
        }
        let pid = current!().tgid_nr_ns(None);
        let rec = Record::new(RealTime::ktime_get(), pid, payload);
        {
            let mut ring = me.shared.ring.lock();
            ring.push(rec);
            me.stats.access_mut(&mut ring).writes += 1;
        }
        me.shared.writes.add(1, Relaxed);
        me.shared.readable.notify_one();
        Ok(len)
    }

    fn read_iter(
        kiocb: Kiocb<'_, KBox<Self>>,
        iov: &mut IovIterDest<'_>,
    ) -> Result<usize> {
        let me = kiocb.file();
        let nonblock = nonblocking(&kiocb);
        let mut line = [0u8; LINE_MAX];
        let n = {
            let mut ring = me.shared.ring.lock();
            while ring.peek().is_none() {
                if nonblock {
                    return Err(EAGAIN);
                }
                me.shared.sleepers.add(1, Relaxed);
                let signal = me.shared.readable.wait_interruptible(&mut ring);
                me.shared.sleepers.add(-1, Relaxed);
                if signal {
                    me.stats.access_mut(&mut ring).interrupted += 1;
                    return Err(ERESTARTSYS);
                }
            }
            let Some(rec) = ring.peek() else {
                return Err(EAGAIN);
            };
            let n = rec.format(&mut line);
            if iov.len() < n {
                return Err(EINVAL);
            }
            ring.pop();
            me.stats.access_mut(&mut ring).reads += 1;
            n
        };
        if iov.copy_to_iter(&line[..n]) != n {
            let mut ring = me.shared.ring.lock();
            me.stats.access_mut(&mut ring).lost += 1;
            return Err(EFAULT);
        }
        Ok(n)
    }

    fn show_fdinfo(me: &RlogFile, m: &SeqFile, _file: &File) {
        let ring = me.shared.ring.lock();
        let s = me.stats.access(&ring);
        seq_print!(
            m,
            "rlog_writes:\t{}\nrlog_reads:\t{}\nrlog_lost:\t{}\n\
             rlog_interrupted:\t{}\n",
            s.writes,
            s.reads,
            s.lost,
            s.interrupted
        );
    }
}
