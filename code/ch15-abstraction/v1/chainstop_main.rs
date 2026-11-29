// SPDX-License-Identifier: GPL-2.0
//! chainstop: shows a bug in the first version of module_notifier.rs. A
//! handler that fails a Going event stops the notifier chain, so the
//! notifiers after it never learn that the module went away.
use kernel::prelude::*;

mod module_notifier;
use module_notifier::{Event, Handler, Module, Registration};

module! {
    type: ChainStop,
    name: "chainstop",
    authors: ["kmod-book"],
    description: "a failing Going handler stops the notifier chain",
    license: "GPL",
}

struct Noisy {
    name: &'static CStr,
    fail_going: bool,
}

impl Handler for Noisy {
    fn notify(&self, event: Event, module: &Module<'_>) -> Result {
        pr_info!("{}: {:?} {}\n", self.name, event, module.name());
        if self.fail_going && event == Event::Going {
            return Err(EBUSY); // safe code, and the API allows it
        }
        Ok(())
    }
}

#[pin_data]
struct ChainStop {
    #[pin]
    first: Registration<Noisy>,
    #[pin]
    second: Registration<Noisy>,
}

impl kernel::InPlaceModule for ChainStop {
    fn init(_module: &'static ThisModule) -> impl PinInit<Self, Error> {
        try_pin_init!(Self {
            first <- Registration::new(Noisy {
                name: c"first",
                fail_going: true,
            }),
            second <- Registration::new(Noisy {
                name: c"second",
                fail_going: false,
            }),
        })
    }
}
