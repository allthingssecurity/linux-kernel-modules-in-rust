// SPDX-License-Identifier: GPL-2.0
//! Two locks taken in opposite orders: no deadlock happens here (one
//! thread), but lockdep sees that two threads could deadlock and says so.
use kernel::{new_mutex, prelude::*, sync::Mutex};

module! {
    type: LockOrder,
    name: "lockorder",
    authors: ["kmod-book"],
    description: "an AB-BA lock order for lockdep",
    license: "GPL",
}

#[pin_data]
struct Pair {
    #[pin]
    config: Mutex<u32>, // lock class named by us
    #[pin]
    stats: Mutex<u64>, // lock class named after file and line
}

struct LockOrder {
    _pair: Pin<KBox<Pair>>,
}

fn update_config(p: &Pair) {
    let mut c = p.config.lock();
    let mut s = p.stats.lock(); // config, then stats
    *c += 1;
    *s += 1;
}

fn read_stats(p: &Pair) -> u64 {
    let s = p.stats.lock();
    let c = p.config.lock(); // stats, then config: the opposite order
    *s + u64::from(*c)
}

impl kernel::Module for LockOrder {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        let pair = KBox::pin_init(
            pin_init!(Pair {
                config <- new_mutex!(0, "lockorder_config"),
                stats <- new_mutex!(0),
            }),
            GFP_KERNEL,
        )?;
        update_config(&pair);
        pr_info!("stats {}\n", read_stats(&pair));
        Ok(LockOrder { _pair: pair })
    }
}
