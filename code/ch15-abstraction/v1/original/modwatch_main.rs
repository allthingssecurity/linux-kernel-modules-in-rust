// SPDX-License-Identifier: GPL-2.0
//! modwatch: logs every module that comes and goes, and refuses to load
//! one module by name, through the safe `module_notifier` abstraction.
use kernel::{
    prelude::*,
    sync::atomic::{Atomic, Relaxed},
};

mod module_notifier;
use module_notifier::{Event, Handler, Module, Registration};

module! {
    type: ModWatch,
    name: "modwatch_v1",
    authors: ["kmod-book"],
    description: "watches module loads with a safe module notifier",
    license: "GPL",
}

/// The module modwatch refuses to load.
const DENY: &CStr = c"rsoops";

struct Watcher {
    events: Atomic<u64>,
}

impl Handler for Watcher {
    fn notify(&self, event: Event, module: &Module<'_>) -> Result {
        let n = self.events.fetch_add(1, Relaxed) + 1;
        pr_info!("event {}: {:?} {}\n", n, event, module.name());
        if event == Event::Coming && module.name() == DENY {
            pr_info!("refusing to load {}\n", DENY);
            return Err(EPERM);
        }
        Ok(())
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
