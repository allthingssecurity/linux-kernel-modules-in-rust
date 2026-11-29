// SPDX-License-Identifier: GPL-2.0
//! Chapter 4: objects that must not move, built in place with pin-init.

use core::pin::Pin;
use kernel::{
    prelude::*,
    sync::{new_mutex, Mutex},
};

module! {
    type: Pinned,
    name: "ch04_pin",
    authors: ["kmod-book"],
    description: "A Mutex built in place",
    license: "GPL",
}

/// A counter behind a kernel mutex. The C struct mutex holds a list head
/// that points at itself, so the struct must stay where it was made.
#[pin_data]
struct Counter {
    #[pin]
    count: Mutex<u64>,
    name: &'static CStr,
}

impl Counter {
    fn new(name: &'static CStr) -> impl PinInit<Self> {
        pin_init!(Self {
            count <- new_mutex!(0),
            name,
        })
    }
}

/// The module's own state is built in place too (InPlaceModule).
/// A pinned type may not implement Drop: drop() would get a &mut it could
/// move from. PinnedDrop gets a Pin<&mut Self> instead.
#[pin_data(PinnedDrop)]
struct Pinned {
    #[pin]
    here: Counter,
    heap: Pin<KBox<Counter>>,
    /// Where pin-init built us, to compare with in drop().
    built_at: usize,
}

impl kernel::InPlaceModule for Pinned {
    fn init(_module: &'static ThisModule) -> impl PinInit<Self, Error> {
        // `this` is the final address of the module's state.
        try_pin_init!(&this in Self {
            here <- Counter::new(c"in the module"),
            // Can fail: no memory is an Err, and init stops cleanly.
            heap: KBox::pin_init(Counter::new(c"on the heap"), GFP_KERNEL)?,
            built_at: this.as_ptr() as usize,
            _: {
                pr_info!("Mutex<u64> is {} bytes\n", size_of::<Mutex<u64>>());
            },
        }? Error)
    }
}

#[cfg(bad)]
fn swap_them(a: &mut Pin<KBox<Counter>>, b: &mut Pin<KBox<Counter>>) {
    // Does not compile: Pin gives out no &mut to a type that is !Unpin.
    core::mem::swap(&mut **a, &mut **b);
}

#[pinned_drop]
impl PinnedDrop for Pinned {
    fn drop(self: Pin<&mut Self>) {
        for c in [&self.here, &*self.heap] {
            let mut n = c.count.lock();
            *n += 1;
            pr_info!("{}: count {}\n", c.name, *n);
        }
        let same = core::ptr::from_ref(&*self) as usize == self.built_at;
        pr_info!("still where it was built: {}\n", same);
    }
}
