// SPDX-License-Identifier: GPL-2.0
//! Chapter 8: a module parameter of a type 7.0's module! macro does not
//! support. build.sh expects this file not to build.

use kernel::prelude::*;

module! {
    type: Bad,
    name: "ch08_bool",
    authors: ["kmod-book"],
    description: "a bool module parameter",
    license: "GPL",
    params: {
        verbose: bool {
            default: false,
            description: "Print every record (a bool)",
        },
    },
}

struct Bad;

impl kernel::Module for Bad {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        Ok(Bad)
    }
}
