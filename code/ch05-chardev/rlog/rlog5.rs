// SPDX-License-Identifier: GPL-2.0
//! rlog5: a flight recorder at /dev/rlog. Each write is one record; each
//! read drains the oldest record as one line of text. See DESIGN.md.

use kernel::{
    fs::{File, Kiocb},
    iov::{IovIterDest, IovIterSource},
    miscdevice::{MiscDevice, MiscDeviceOptions, MiscDeviceRegistration},
    prelude::*,
    time::{ClockSource, RealTime},
};

mod ring;
use ring::{Record, Ring, LINE_MAX, MAX_PAYLOAD};

module! {
    type: Rlog,
    name: "rlog5",
    authors: ["kmod-book"],
    description: "rlog v1: a flight recorder misc device",
    license: "GPL",
}

kernel::sync::global_lock! {
    // SAFETY: Rlog::init calls RING.init() before anything else uses RING.
    unsafe(uninit) static RING: Mutex<Ring> = Ring::new();
}

struct Rlog {
    _misc: Pin<KBox<MiscDeviceRegistration<RlogFile>>>,
}

impl kernel::Module for Rlog {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        // SAFETY: init runs once, before the device exists.
        unsafe { RING.init() };
        RING.lock().alloc()?;
        let opts = MiscDeviceOptions { name: c"rlog" };
        let misc = match KBox::pin_init(
            MiscDeviceRegistration::register(opts),
            GFP_KERNEL,
        ) {
            Ok(m) => m,
            Err(e) => {
                RING.lock().free();
                return Err(e);
            }
        };
        pr_info!(
            "loaded, {} records of {} bytes\n",
            ring::RECORDS,
            MAX_PAYLOAD
        );
        Ok(Rlog { _misc: misc })
    }
}

impl Drop for Rlog {
    fn drop(&mut self) {
        let mut ring = RING.lock();
        pr_info!(
            "unloading: {} written, {} overwritten\n",
            ring.written(),
            ring.overwritten
        );
        // Files can outlive the registration; they find an empty ring.
        ring.free();
    }
}

/// What open() stores in the file. rlog5 keeps no state per open file.
struct RlogFile;

#[vtable]
impl MiscDevice for RlogFile {
    type Ptr = ();

    fn open(_file: &File, _misc: &MiscDeviceRegistration<Self>) -> Result {
        Ok(())
    }

    fn write_iter(
        _kiocb: Kiocb<'_, ()>,
        iov: &mut IovIterSource<'_>,
    ) -> Result<usize> {
        let len = iov.len();
        if len == 0 {
            return Ok(0);
        }
        // One trailing newline is allowed on top of MAX_PAYLOAD.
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
        RING.lock().push(rec);
        Ok(len)
    }

    fn read_iter(
        _kiocb: Kiocb<'_, ()>,
        iov: &mut IovIterDest<'_>,
    ) -> Result<usize> {
        let mut line = [0u8; LINE_MAX];
        // The lock is held across the copy, so a failed copy can leave the
        // record in place for the next read.
        let mut ring = RING.lock();
        let Some(rec) = ring.peek() else {
            return Ok(0);
        };
        let n = rec.format(&mut line);
        if iov.len() < n {
            return Err(EINVAL);
        }
        if iov.copy_to_iter(&line[..n]) != n {
            return Err(EFAULT);
        }
        ring.pop();
        Ok(n)
    }
}
