// SPDX-License-Identifier: GPL-2.0
//! uafc fixed: every open file owns a reference to the shared buffer, so
//! closing one file frees nothing that another file still uses.
use kernel::{
    fs::{File, Kiocb},
    iov::IovIterDest,
    miscdevice::{MiscDevice, MiscDeviceOptions, MiscDeviceRegistration},
    prelude::*,
    sync::Arc,
};

module! {
    type: UafcArc,
    name: "uafc_arc",
    authors: ["kmod-book"],
    description: "uafc with the use-after-free fixed",
    license: "GPL",
}

struct Buf {
    len: usize,
    data: [u8; 64],
}

kernel::sync::global_lock! {
    // SAFETY: Initialized in module initializer before first use.
    unsafe(uninit) static SHARED: Mutex<Option<Arc<Buf>>> = None;
}

struct UafFile {
    buf: Arc<Buf>,
}

#[vtable]
impl MiscDevice for UafFile {
    type Ptr = KBox<Self>;

    fn open(
        _file: &File,
        _misc: &MiscDeviceRegistration<Self>,
    ) -> Result<KBox<Self>> {
        let mut shared = SHARED.lock();
        let buf = match &*shared {
            Some(buf) => buf.clone(),
            None => Arc::new(Buf::hello(), GFP_KERNEL)?,
        };
        *shared = Some(buf.clone());
        Ok(KBox::new(UafFile { buf }, GFP_KERNEL)?)
    }

    fn release(_me: KBox<Self>, _file: &File) {
        // As uafc.c: forget the shared buffer. Dropping `_me` drops this
        // file's reference; the buffer goes when the last file closes.
        *SHARED.lock() = None;
    }

    fn read_iter(
        mut kiocb: Kiocb<'_, KBox<Self>>,
        iov: &mut IovIterDest<'_>,
    ) -> Result<usize> {
        let buf = kiocb.file().buf.clone();
        iov.simple_read_from_buffer(kiocb.ki_pos_mut(), &buf.data[..buf.len])
    }
}

impl Buf {
    fn hello() -> Self {
        let msg = b"hello from uafc_arc\n";
        let mut data = [0; 64];
        data[..msg.len()].copy_from_slice(msg);
        Buf {
            len: msg.len(),
            data,
        }
    }
}

#[pin_data]
struct UafcArc {
    #[pin]
    _dev: MiscDeviceRegistration<UafFile>,
}

impl kernel::InPlaceModule for UafcArc {
    fn init(_module: &'static ThisModule) -> impl PinInit<Self, Error> {
        // SAFETY: Called exactly once, before any use of SHARED.
        unsafe { SHARED.init() };
        let opts = MiscDeviceOptions { name: c"uafc_arc" };
        try_pin_init!(Self {
            _dev <- MiscDeviceRegistration::register(opts)
        })
    }
}
