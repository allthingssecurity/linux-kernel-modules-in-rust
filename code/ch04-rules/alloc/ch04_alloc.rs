// SPDX-License-Identifier: GPL-2.0
//! Chapter 4: every allocation can fail, and the caller says how it may
//! wait (the GFP flags).

use kernel::prelude::*;

module! {
    type: Alloc,
    name: "ch04_alloc",
    authors: ["kmod-book"],
    description: "Allocations that fail",
    license: "GPL",
    params: {
        mib: usize {
            default: 1,
            description: "MiB to allocate",
        },
        kv: u32 {
            default: 0,
            description: "0: KVec (kmalloc), 1: KVVec (kmalloc or vmalloc)",
        },
    },
}

struct Alloc;

impl kernel::Module for Alloc {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        let mib = *module_parameters::mib.value();
        let bytes = mib.checked_mul(1 << 20).ok_or(EINVAL)?;
        // GFP_KERNEL: we are in process context and may sleep while the
        // kernel reclaims memory. In an interrupt handler it would be
        // GFP_ATOMIC.
        let cap = if *module_parameters::kv.value() == 0 {
            // Physically contiguous memory from kmalloc.
            KVec::<u8>::with_capacity(bytes, GFP_KERNEL)
                .inspect_err(|e| pr_err!("KVec of {} MiB: {:?}\n", mib, e))?
                .capacity()
        } else {
            // kmalloc first, vmalloc (virtually contiguous) if that fails.
            KVVec::<u8>::with_capacity(bytes, GFP_KERNEL)
                .inspect_err(|e| pr_err!("KVVec of {} MiB: {:?}\n", mib, e))?
                .capacity()
        };
        // The vector is dropped here, which frees it.
        pr_info!("got {} MiB (capacity {} bytes)\n", mib, cap);
        Ok(Alloc)
    }
}
