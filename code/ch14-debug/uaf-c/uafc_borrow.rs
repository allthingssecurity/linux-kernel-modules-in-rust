// SPDX-License-Identifier: GPL-2.0
//! uafc's design in safe Rust: one buffer shared by every open file,
//! freed when a file is closed. This file does not compile, on purpose.
use kernel::{
    fs::{File, Kiocb},
    iov::IovIterDest,
    miscdevice::{MiscDevice, MiscDeviceOptions, MiscDeviceRegistration},
    prelude::*,
};

module! {
    type: UafcBorrow,
    name: "uafc_borrow",
    authors: ["kmod-book"],
    description: "uafc in safe Rust (does not compile)",
    license: "GPL",
}

struct Buf {
    len: usize,
    data: [u8; 64],
}

kernel::sync::global_lock! {
    // SAFETY: Initialized in module initializer before first use.
    unsafe(uninit) static SHARED: Mutex<Option<KBox<Buf>>> = None;
}

struct UafFile {
    buf: &'static Buf,
}

#[vtable]
impl MiscDevice for UafFile {
    type Ptr = KBox<Self>;

    fn open(
        _f: &File,
        _m: &MiscDeviceRegistration<Self>,
    ) -> Result<KBox<Self>> {
        let mut sh = SHARED.lock();
        if sh.is_none() {
            *sh = Some(KBox::new(Buf::hello(), GFP_KERNEL)?);
        }
        // Give the file a reference to the shared buffer, as uafc.c does.
        let b: &'static Buf = sh.as_deref().ok_or(ENOMEM)?;
        Ok(KBox::new(UafFile { buf: b }, GFP_KERNEL)?)
    }

    fn release(_me: KBox<Self>, _file: &File) {
        // Free the shared buffer, as uafc.c does.
        *SHARED.lock() = None;
    }

    fn read_iter(
        mut kiocb: Kiocb<'_, KBox<Self>>,
        iov: &mut IovIterDest<'_>,
    ) -> Result<usize> {
        let buf = kiocb.file().buf;
        iov.simple_read_from_buffer(kiocb.ki_pos_mut(), &buf.data[..buf.len])
    }
}

impl Buf {
    fn hello() -> Self {
        let msg = b"hello from uafc_borrow\n";
        let mut data = [0; 64];
        data[..msg.len()].copy_from_slice(msg);
        Buf {
            len: msg.len(),
            data,
        }
    }
}

#[pin_data]
struct UafcBorrow {
    #[pin]
    _dev: MiscDeviceRegistration<UafFile>,
}

impl kernel::InPlaceModule for UafcBorrow {
    fn init(_module: &'static ThisModule) -> impl PinInit<Self, Error> {
        // SAFETY: Called exactly once, before any use of SHARED.
        unsafe { SHARED.init() };
        let opts = MiscDeviceOptions {
            name: c"uafc_borrow",
        };
        try_pin_init!(Self { _dev <- MiscDeviceRegistration::register(opts) })
    }
}
