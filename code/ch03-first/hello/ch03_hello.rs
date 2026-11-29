// SPDX-License-Identifier: GPL-2.0
//! Chapter 3: a first module, with one parameter.

use kernel::prelude::*;

module! {
    type: Hello,
    name: "ch03_hello",
    authors: ["kmod-book"],
    description: "Says hello a configurable number of times",
    license: "GPL",
    params: {
        repeat: u32 {
            default: 1,
            description: "How many times to say hello (at most 5)",
        },
    },
}

/// The module's state lives as long as the module is loaded.
struct Hello {
    said: u32,
}

impl kernel::Module for Hello {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        let repeat = *module_parameters::repeat.value();
        // A parameter comes from whoever loads us: check it before use.
        if repeat > 5 {
            pr_err!("repeat={} is too many\n", repeat);
            return Err(EINVAL);
        }
        for i in 1..=repeat {
            pr_info!("hello {} of {}\n", i, repeat);
        }
        Ok(Hello { said: repeat })
    }
}

impl Drop for Hello {
    fn drop(&mut self) {
        pr_info!("goodbye after {} hellos\n", self.said);
    }
}
