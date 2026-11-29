// SPDX-License-Identifier: GPL-2.0
//! rlog7: rlog with blocking reads. An empty ring puts readers to sleep on a
//! condition variable until a write arrives or a signal interrupts them; a
//! timer prints write statistics every few seconds.

use kernel::{
    bindings,
    fs::{File, Kiocb},
    iov::{IovIterDest, IovIterSource},
    miscdevice::{MiscDevice, MiscDeviceOptions, MiscDeviceRegistration},
    new_condvar, new_mutex,
    prelude::*,
    seq_file::{seq_print, SeqFile},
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
};

mod ring;
use ring::{Record, Ring, LINE_MAX, MAX_PAYLOAD};

/// How often the timer looks at the counters.
const STATS_PERIOD: Delta = Delta::from_secs(5);

module! {
    type: Rlog,
    name: "rlog7",
    authors: ["kmod-book"],
    description: "rlog v3: blocking reads",
    license: "GPL",
}

#[pin_data]
struct Shared {
    #[pin]
    ring: Mutex<Ring>,
    /// Readers wait here for the ring to become non-empty.
    #[pin]
    readable: CondVar,
    #[pin]
    timer: HrTimer<Shared>,
    /// Written outside the ring's lock, so the timer (which runs in softirq
    /// context and may not take a mutex) can read them.
    writes: Atomic<u64>,
    sleepers: Atomic<i32>,
    reported: Atomic<u64>,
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
                STATS_PERIOD.as_millis() / 1000,
                this.sleepers.load(Relaxed)
            );
        }
        ctx.forward_now(STATS_PERIOD);
        HrTimerRestart::Restart
    }
}

kernel::sync::global_lock! {
    // SAFETY: Rlog::init calls DEVICE.init() before anything uses it.
    unsafe(uninit) static DEVICE: Mutex<Option<Arc<Shared>>> = None;
}

struct Rlog {
    // Fields drop in this order: stop the timer, then the device.
    _timer: ArcHrTimerHandle<Shared>,
    _misc: Pin<KBox<MiscDeviceRegistration<RlogFile>>>,
}

impl kernel::Module for Rlog {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        // SAFETY: init runs once, before the device exists.
        unsafe { DEVICE.init() };
        let mut ring = Ring::new();
        ring.alloc()?;
        let shared = Arc::pin_init(
            pin_init!(Shared {
                ring <- new_mutex!(ring, "rlog7_ring"),
                readable <- new_condvar!("rlog7_readable"),
                timer <- HrTimer::new(),
                writes: Atomic::new(0),
                sleepers: Atomic::new(0),
                reported: Atomic::new(0),
            }),
            GFP_KERNEL,
        )?;
        *DEVICE.lock() = Some(shared.clone());
        let opts = MiscDeviceOptions { name: c"rlog" };
        let misc =
            KBox::pin_init(MiscDeviceRegistration::register(opts), GFP_KERNEL)
                .inspect_err(|_| drop(DEVICE.lock().take()))?;
        let timer = shared.start(STATS_PERIOD);
        pr_info!("loaded\n");
        Ok(Rlog {
            _timer: timer,
            _misc: misc,
        })
    }
}

impl Drop for Rlog {
    fn drop(&mut self) {
        if let Some(shared) = DEVICE.lock().take() {
            let ring = shared.ring.lock();
            pr_info!(
                "unloading: {} written, {} overwritten\n",
                ring.written(),
                ring.overwritten
            );
        }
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
        // One record can satisfy one reader.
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
                // Drops the lock while asleep; true if a signal woke us.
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
