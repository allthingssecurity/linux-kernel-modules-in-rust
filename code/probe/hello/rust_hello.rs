// SPDX-License-Identifier: GPL-2.0
//! Probe: the smallest Rust module, to check the lab.
use kernel::prelude::*;

module! {
    type: Hello,
    name: "rust_hello",
    authors: ["kmod-book"],
    description: "lab probe",
    license: "GPL",
}

struct Hello;

impl kernel::Module for Hello {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        pr_info!("hello from Rust\n");
        Ok(Hello)
    }
}

impl Drop for Hello {
    fn drop(&mut self) {
        pr_info!("goodbye from Rust\n");
    }
}
