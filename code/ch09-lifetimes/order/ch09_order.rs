// SPDX-License-Identifier: GPL-2.0
//! ch09_order: what is dropped, and in which order, when a module unloads
//! and when its init fails halfway. Every piece prints when it is dropped.

use kernel::prelude::*;

module! {
    type: Order,
    name: "ch09_order",
    authors: ["kmod-book"],
    description: "drop order on unload and on a failed init",
    license: "GPL",
    params: {
        fail_at: u32 {
            default: 0,
            description: "Fail init at step N (1 to 4), 0 for never",
        },
    },
}

struct Piece(&'static str);

impl Drop for Piece {
    fn drop(&mut self) {
        pr_info!("drop {}\n", self.0);
    }
}

/// A static is never dropped: its destructor would run after the module's
/// code is gone, so Rust doesn't run destructors of statics at all.
static FOREVER: Piece = Piece("FOREVER");

struct Inner {
    _x: Piece,
    _y: Piece,
}

struct Order {
    _first: Piece,
    _inner: Inner,
    _last: Piece,
}

fn step(n: u32, name: &'static str) -> Result<Piece> {
    if *module_parameters::fail_at.value() == n {
        pr_info!("step {}: {} fails\n", n, name);
        return Err(ENOMEM);
    }
    pr_info!("step {}: {} built\n", n, name);
    Ok(Piece(name))
}

impl kernel::Module for Order {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        let first = step(1, "first")?;
        let x = step(2, "inner.x")?;
        let y = step(3, "inner.y")?;
        let last = step(4, "last")?;
        pr_info!("init done (the static {} exists too)\n", FOREVER.0);
        Ok(Order {
            _first: first,
            _inner: Inner { _x: x, _y: y },
            _last: last,
        })
    }
}

impl Drop for Order {
    fn drop(&mut self) {
        pr_info!("Order::drop runs first\n");
    }
}
