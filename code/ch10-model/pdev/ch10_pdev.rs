// SPDX-License-Identifier: GPL-2.0
//! Creates two platform devices named "ch10_plat". On a real board the
//! device tree or ACPI describes such devices; here a module plays the
//! board. The kernel crate has no safe API for this in 7.0, so we call C.
use kernel::{bindings, error::from_err_ptr, prelude::*};

/// One registered platform device.
struct PlatDev(*mut bindings::platform_device);

impl PlatDev {
    fn new(id: i32) -> Result<Self> {
        let info = bindings::platform_device_info {
            name: c"ch10_plat".as_char_ptr(),
            id,
            ..Default::default()
        };
        // SAFETY: `info` is valid for the call. The C side copies the
        // name and the fields it needs; it keeps no pointer to `info`.
        let pdev = unsafe { bindings::platform_device_register_full(&info) };
        Ok(Self(from_err_ptr(pdev)?))
    }
}

impl Drop for PlatDev {
    fn drop(&mut self) {
        // SAFETY: `self.0` came from a successful
        // platform_device_register_full() and is unregistered only here.
        unsafe { bindings::platform_device_unregister(self.0) };
    }
}

// SAFETY: The pointer is used only by `drop`, and
// platform_device_unregister() may be called from any thread.
unsafe impl Send for PlatDev {}
// SAFETY: `&PlatDev` gives no access to the pointer.
unsafe impl Sync for PlatDev {}

struct Ch10Pdev {
    _devs: [PlatDev; 2],
}

impl kernel::Module for Ch10Pdev {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        let devs = [PlatDev::new(0)?, PlatDev::new(1)?];
        pr_info!("registered ch10_plat.0 and ch10_plat.1\n");
        Ok(Self { _devs: devs })
    }
}

module! {
    type: Ch10Pdev,
    name: "ch10_pdev",
    authors: ["kmod-book"],
    description: "Chapter 10: two platform devices for ch10_plat",
    license: "GPL",
}
