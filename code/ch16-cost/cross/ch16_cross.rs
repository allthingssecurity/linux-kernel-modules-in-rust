// SPDX-License-Identifier: GPL-2.0
//! ch16_cross: what a call through rust/helpers costs. At load time it
//! times ROUNDS iterations of four loops and prints picoseconds per
//! iteration. refcount_inc(), spin_lock() and spin_unlock() are static
//! inline in C, so Rust reaches them through rust_helper_* functions in
//! vmlinux. mutex_lock() is a real function on this kernel, and both
//! languages call it directly; Rust's guard adds a call to the helper for
//! lockdep_assert_held(), which is empty without lockdep. The C twin,
//! ch16_cross_c, runs the same loops. Load it pinned to one CPU:
//! `taskset -c 1 insmod ch16_cross.ko`.

use core::hint::black_box;
use kernel::{
    new_mutex, new_spinlock,
    prelude::*,
    sync::Refcount,
    time::{Instant, Monotonic},
};

module! {
    type: Cross,
    name: "ch16_cross",
    authors: ["kmod-book"],
    description: "Times calls through the Rust helpers",
    license: "GPL",
}

const ROUNDS: i64 = 10_000_000;

/// Runs `f` ROUNDS times; returns picoseconds per round.
fn time(mut f: impl FnMut()) -> i64 {
    let t = Instant::<Monotonic>::now();
    for _ in 0..ROUNDS {
        f();
    }
    t.elapsed().as_nanos() * 1000 / ROUNDS
}

struct Cross;

impl kernel::Module for Cross {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        let spin = KBox::pin_init(new_spinlock!(0u64), GFP_KERNEL)?;
        let mutex = KBox::pin_init(new_mutex!(0u64), GFP_KERNEL)?;
        let rc = Refcount::new(1);

        // black_box keeps the empty loop from being optimised away.
        let empty = time(|| black_box(()));
        let inc = time(|| rc.inc());
        // wrapping_add: the C twin's ++ has no overflow check either.
        let sl = time(|| {
            let mut g = spin.lock();
            *g = g.wrapping_add(1);
        });
        let ml = time(|| {
            let mut g = mutex.lock();
            *g = g.wrapping_add(1);
        });
        pr_info!(
            "ps/round: empty {} refcount_inc {} spin {} mutex {}\n",
            empty,
            inc,
            sl,
            ml
        );
        // Keep the counters alive so the loops can't be dropped.
        pr_info!("check: spin {} mutex {}\n", *spin.lock(), *mutex.lock());
        Ok(Cross)
    }
}
