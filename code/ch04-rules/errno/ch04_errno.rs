// SPDX-License-Identifier: GPL-2.0
//! Chapter 4: init returns a Result, and the error code reaches insmod.

use kernel::prelude::*;

module! {
    type: Errno,
    name: "ch04_errno",
    authors: ["kmod-book"],
    description: "Fails init with a chosen error code",
    license: "GPL",
    params: {
        err: i32 {
            default: 0,
            description: "Positive errno to fail init with (0: load)",
        },
    },
}

struct Errno;

impl kernel::Module for Errno {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        let err = *module_parameters::err.value();
        if err == 0 {
            pr_info!("loaded\n");
            return Ok(Errno);
        }
        // Kernel error codes are negative. from_errno() refuses values
        // outside -4095..=-1 and gives EINVAL instead.
        let e = Error::from_errno(-err);
        pr_info!("failing init with {:?} ({})\n", e, e.to_errno());
        Err(e)
    }
}
