// SPDX-License-Identifier: GPL-2.0
//! modwatch: logs every module that comes and goes, and refuses to load
//! one module by name, through the safe `module_notifier` abstraction.
use kernel::{
    prelude::*,
    sync::atomic::{Atomic, Relaxed},
};

mod module_notifier;
use module_notifier::{Handler, Module, Registration};

module! {
    type: ModWatch,
    name: "modwatch",
    authors: ["kmod-book"],
    description: "watches module loads with a safe module notifier",
    license: "GPL",
}

/// The module modwatch refuses to load.
const DENY: &CStr = c"rsoops";

struct Watcher {
    events: Atomic<u64>,
}

impl Watcher {
    fn log(&self, what: &str, module: &Module<'_>) {
        let n = self.events.fetch_add(1, Relaxed) + 1;
        pr_info!("event {}: {} {}\n", n, what, module.name());
    }
}

impl Handler for Watcher {
    fn coming(&self, module: &Module<'_>) -> Result {
        self.log("coming", module);
        if module.name() == DENY {
            pr_info!("refusing to load {}\n", DENY);
            return Err(EPERM);
        }
        Ok(())
    }

    fn live(&self, module: &Module<'_>) {
        self.log("live", module);
    }

    fn going(&self, module: &Module<'_>) {
        self.log("going", module);
    }
}

#[pin_data]
struct ModWatch {
    #[pin]
    reg: Registration<Watcher>,
}

impl kernel::InPlaceModule for ModWatch {
    fn init(_module: &'static ThisModule) -> impl PinInit<Self, Error> {
        let watcher = Watcher {
            events: Atomic::new(0),
        };
        try_pin_init!(Self {
            reg <- Registration::new(watcher)
        })
    }
}
