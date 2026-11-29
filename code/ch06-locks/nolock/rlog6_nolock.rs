// SPDX-License-Identifier: GPL-2.0
//! rlog6_nolock: three ways to share the ring without a lock. None of them
//! builds; build.sh keeps the compiler's errors. ATTEMPT=plain|refcell|static
use kernel::{
    fs::{File, Kiocb},
    iov::IovIterSource,
    miscdevice::{MiscDevice, MiscDeviceRegistration},
    prelude::*,
};

#[cfg(not(attempt_static))]
use kernel::sync::Arc;

mod ring;
use ring::{Record, Ring};

module! {
    type: Nolock,
    name: "rlog6_nolock",
    authors: ["kmod-book"],
    description: "does not build",
    license: "GPL",
}

struct Nolock;

impl kernel::Module for Nolock {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        Ok(Nolock)
    }
}

#[cfg(attempt_plain)]
struct Shared {
    ring: Ring,
}

#[cfg(attempt_refcell)]
struct Shared {
    ring: core::cell::RefCell<Ring>,
}

#[cfg(attempt_static)]
static mut RING: Ring = Ring::new();

struct RlogFile {
    #[cfg(not(attempt_static))]
    shared: Arc<Shared>,
}

#[vtable]
impl MiscDevice for RlogFile {
    type Ptr = KBox<Self>;

    fn open(
        _file: &File,
        _misc: &MiscDeviceRegistration<Self>,
    ) -> Result<KBox<Self>> {
        Err(ENODEV)
    }

    fn write_iter(
        kiocb: Kiocb<'_, KBox<Self>>,
        _iov: &mut IovIterSource<'_>,
    ) -> Result<usize> {
        let me = kiocb.file();
        let rec = Record::new(0, 0, b"x");
        #[cfg(attempt_plain)]
        me.shared.ring.push(rec);
        #[cfg(attempt_refcell)]
        me.shared.ring.borrow_mut().push(rec);
        #[cfg(attempt_static)]
        RING.push(rec);
        let _ = me;
        Ok(1)
    }
}
