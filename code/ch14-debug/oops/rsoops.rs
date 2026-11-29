// SPDX-License-Identifier: GPL-2.0
//! An oops from Rust: `unsafe` code that trusts a pointer it should not.
use kernel::prelude::*;

module! {
    type: RsOops,
    name: "rsoops",
    authors: ["kmod-book"],
    description: "a NULL pointer dereference in unsafe Rust",
    license: "GPL",
    params: {
        index: u32 {
            default: 0,
            description: "record to look up (1 is missing)",
        },
    },
}

struct Rec {
    len: u32,
}

static RECS: [Rec; 1] = [Rec { len: 42 }];

fn find(index: u32) -> *const Rec {
    match RECS.get(index as usize) {
        Some(r) => r,
        None => core::ptr::null(), // C habit: NULL means "not found"
    }
}

#[inline(never)]
fn rec_len(rec: *const Rec) -> u32 {
    // SAFETY: Callers pass a pointer from `find`. (Wrong: `find` can
    // return NULL, and nobody checks.)
    unsafe { core::ptr::read_volatile(&raw const (*rec).len) }
}

struct RsOops;

impl kernel::Module for RsOops {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        let i = *module_parameters::index.value();
        let rec = find(i);
        pr_info!("record {} has length {}\n", i, rec_len(rec));
        Ok(RsOops)
    }
}
