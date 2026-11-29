// SPDX-License-Identifier: GPL-2.0
//! Chapter 4: an integer overflow in a kernel built with
//! CONFIG_RUST_OVERFLOW_CHECKS=y. Loading it with add=10 panics, and the
//! panic becomes a kernel BUG. Load it on a VM you can reset.

use kernel::prelude::*;

module! {
    type: Overflow,
    name: "ch04_panic",
    authors: ["kmod-book"],
    description: "Adds to a u8 until it overflows",
    license: "GPL",
    params: {
        add: u8 {
            default: 5,
            description: "Added to 250 in a u8",
        },
        checked: u32 {
            default: 0,
            description: "1: use checked_add and fail cleanly",
        },
    },
}

const START: u8 = 250;

struct Overflow;

impl kernel::Module for Overflow {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        let add = *module_parameters::add.value();
        let sum = if *module_parameters::checked.value() == 1 {
            // The overflow becomes a value we must handle.
            START.checked_add(add).ok_or_else(|| {
                pr_err!("{} + {} does not fit in a u8\n", START, add);
                EOVERFLOW
            })?
        } else {
            // With overflow checks on, this panics when add > 5.
            START + add
        };
        pr_info!("{} + {} = {}\n", START, add, sum);
        Ok(Overflow)
    }
}
