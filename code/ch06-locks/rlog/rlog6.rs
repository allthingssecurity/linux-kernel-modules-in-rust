// SPDX-License-Identifier: GPL-2.0
//! rlog6: rlog for many writers. The ring lives in an `Arc<Shared>` that
//! every open file holds; per-file counters are protected by the ring's
//! lock through `LockedBy`. Build with `make SPIN=1` for a spinlock.

use kernel::{
    fs::{File, Kiocb},
    iov::{IovIterDest, IovIterSource},
    miscdevice::{MiscDevice, MiscDeviceOptions, MiscDeviceRegistration},
    prelude::*,
    seq_file::{seq_print, SeqFile},
    sync::{Arc, LockedBy},
    time::{ClockSource, RealTime},
};

mod ring;
use ring::{Record, Ring, LINE_MAX, MAX_PAYLOAD};

#[cfg(not(rlog_spin))]
type RingLock = kernel::sync::Mutex<Ring>;
#[cfg(not(rlog_spin))]
const LOCK: &str = "mutex";
#[cfg(rlog_spin)]
type RingLock = kernel::sync::SpinLock<Ring>;
#[cfg(rlog_spin)]
const LOCK: &str = "spinlock";

module! {
    type: Rlog,
    name: "rlog6",
    authors: ["kmod-book"],
    description: "rlog v2: many writers",
    license: "GPL",
}

/// Everything the open files share.
#[pin_data]
struct Shared {
    #[pin]
    ring: RingLock,
}

impl Shared {
    fn new(ring: Ring) -> impl PinInit<Self> {
        #[cfg(not(rlog_spin))]
        let lock = kernel::new_mutex!(ring, "rlog6_ring");
        #[cfg(rlog_spin)]
        let lock = kernel::new_spinlock!(ring, "rlog6_ring");
        pin_init!(Shared { ring <- lock })
    }
}

kernel::sync::global_lock! {
    // SAFETY: Rlog::init calls DEVICE.init() before anything uses it.
    unsafe(uninit) static DEVICE: Mutex<Option<Arc<Shared>>> = None;
}

struct Rlog {
    _misc: Pin<KBox<MiscDeviceRegistration<RlogFile>>>,
}

impl kernel::Module for Rlog {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        // SAFETY: init runs once, before the device exists.
        unsafe { DEVICE.init() };
        // Allocate before locking: a spinlock holder must not sleep.
        let mut ring = Ring::new();
        ring.alloc()?;
        *DEVICE.lock() = Some(Arc::pin_init(Shared::new(ring), GFP_KERNEL)?);
        let opts = MiscDeviceOptions { name: c"rlog" };
        let misc =
            KBox::pin_init(MiscDeviceRegistration::register(opts), GFP_KERNEL)
                .inspect_err(|_| drop(DEVICE.lock().take()))?;
        pr_info!("loaded, ring lock: {}\n", LOCK);
        Ok(Rlog { _misc: misc })
    }
}

impl Drop for Rlog {
    fn drop(&mut self) {
        // The module's reference goes; open files keep theirs.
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
}

/// One open file of /dev/rlog.
struct RlogFile {
    shared: Arc<Shared>,
    /// Only touched with `shared.ring` locked.
    stats: LockedBy<FileStats, Ring>,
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
        // Copy and build the record before taking the lock.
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

        let mut ring = me.shared.ring.lock();
        ring.push(rec);
        me.stats.access_mut(&mut ring).writes += 1;
        Ok(len)
    }

    fn read_iter(
        kiocb: Kiocb<'_, KBox<Self>>,
        iov: &mut IovIterDest<'_>,
    ) -> Result<usize> {
        let me = kiocb.file();
        let mut line = [0u8; LINE_MAX];
        let n = {
            let mut ring = me.shared.ring.lock();
            let Some(rec) = ring.peek() else {
                return Ok(0);
            };
            let n = rec.format(&mut line);
            if iov.len() < n {
                return Err(EINVAL);
            }
            ring.pop();
            me.stats.access_mut(&mut ring).reads += 1;
            n
        };
        // The copy may fault and sleep, so it runs with the lock dropped;
        // the record is already out of the ring.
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
            "rlog_writes:\t{}\nrlog_reads:\t{}\nrlog_lost:\t{}\n",
            s.writes,
            s.reads,
            s.lost
        );
    }
}
