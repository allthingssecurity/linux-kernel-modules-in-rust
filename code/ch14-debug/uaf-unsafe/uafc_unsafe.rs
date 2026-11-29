// SPDX-License-Identifier: GPL-2.0
//! uafc's bug in Rust: raw pointers and `unsafe` let the C design through
//! the compiler, and KASAN catches it at run time.
use core::ptr::null_mut;
use kernel::{
    fs::{File, Kiocb},
    iov::IovIterDest,
    miscdevice::{MiscDevice, MiscDeviceOptions, MiscDeviceRegistration},
    prelude::*,
};

module! {
    type: UafcUnsafe,
    name: "uafc_unsafe",
    authors: ["kmod-book"],
    description: "uafc's use-after-free in unsafe Rust",
    license: "GPL",
}

struct Buf {
    len: usize,
    data: [u8; 64],
}

struct RawBuf(*mut Buf);

// SAFETY: The buffer stays valid while any file can reach it. (This is
// what uafc.c assumes too, and it is false.)
unsafe impl Send for RawBuf {}
// SAFETY: See above.
unsafe impl Sync for RawBuf {}

kernel::sync::global_lock! {
    // SAFETY: Initialized in module initializer before first use.
    unsafe(uninit) static SHARED: Mutex<RawBuf> = RawBuf(null_mut());
}

#[vtable]
impl MiscDevice for RawBuf {
    type Ptr = KBox<Self>;

    fn open(
        _file: &File,
        _misc: &MiscDeviceRegistration<Self>,
    ) -> Result<KBox<Self>> {
        let mut shared = SHARED.lock();
        if shared.0.is_null() {
            shared.0 = KBox::into_raw(KBox::new(Buf::hello(), GFP_KERNEL)?);
        }
        Ok(KBox::new(RawBuf(shared.0), GFP_KERNEL)?)
    }

    fn release(me: KBox<Self>, _file: &File) {
        SHARED.lock().0 = null_mut();
        // SAFETY: `me.0` came from `KBox::into_raw` in `open`. (Wrong: it
        // may also be in use by every other open file.)
        drop(unsafe { KBox::from_raw(me.0) });
    }

    fn read_iter(
        mut kiocb: Kiocb<'_, KBox<Self>>,
        iov: &mut IovIterDest<'_>,
    ) -> Result<usize> {
        // SAFETY: The buffer lives as long as this file. (Wrong, see
        // `release`.)
        let buf = unsafe { &*kiocb.file().0 };
        iov.simple_read_from_buffer(kiocb.ki_pos_mut(), &buf.data[..buf.len])
    }
}

impl Buf {
    fn hello() -> Self {
        let msg = b"hello from uafc_unsafe\n";
        let mut data = [0; 64];
        data[..msg.len()].copy_from_slice(msg);
        Buf {
            len: msg.len(),
            data,
        }
    }
}

#[pin_data]
struct UafcUnsafe {
    #[pin]
    _dev: MiscDeviceRegistration<RawBuf>,
}

impl kernel::InPlaceModule for UafcUnsafe {
    fn init(_module: &'static ThisModule) -> impl PinInit<Self, Error> {
        // SAFETY: Called exactly once, before any use of SHARED.
        unsafe { SHARED.init() };
        let opts = MiscDeviceOptions {
            name: c"uafc_unsafe",
        };
        try_pin_init!(Self {
            _dev <- MiscDeviceRegistration::register(opts)
        })
    }
}
