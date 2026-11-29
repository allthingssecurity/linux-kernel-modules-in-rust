// SPDX-License-Identifier: GPL-2.0
//! Chapter 4: C strings and the formatting macros.

use kernel::{c_str, prelude::*, str::CString};

module! {
    type: Strings,
    name: "ch04_cstr",
    authors: ["kmod-book"],
    description: "CStr, CString and fmt!",
    license: "GPL",
}

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

struct Strings;

impl kernel::Module for Strings {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        // A C string literal (Rust 1.77) and the older kernel macro: both
        // are &CStr, checked at compile time for a single trailing NUL.
        let lit: &CStr = c"rlog";
        let old: &CStr = c_str!("rlog");
        // fmt! splits each argument at its first `=`, so `lit == old`
        // cannot be an argument (make EQ=y shows the error). Name it.
        let same = lit == old;
        let n = lit.count_bytes();
        pr_info!("{} is {} bytes + NUL, same: {}\n", lit, n, same);
        #[cfg(eq_bug)]
        pr_info!("same: {}\n", lit == old);

        // A CString owns its bytes, so building one allocates (and can
        // fail). fmt! is the kernel's format_args!.
        let dev = CString::try_from_fmt(fmt!("{}{}", lit, 7))?;
        let len = dev.to_bytes_with_nul().len();
        pr_info!("built {:?}, {} bytes with NUL\n", &*dev, len);

        // Bytes from outside are checked, not trusted.
        let raw: &[u8] = &[b'a', 0, b'b', 0];
        let bad = CStr::from_bytes_with_nul(raw);
        pr_info!("from_bytes_with_nul(a NUL b NUL): {:?}\n", bad.is_ok());

        // Display escapes what isn't printable ASCII.
        pr_info!("penguin: {}\n", c"\u{1f427}");
        let p = Point { x: 1, y: -2 };
        pr_info!("hex {:#x}, padded [{:>5}], debug {:?}\n", 48879, 42, p);
        pr_info!("{p:?} has x = {} and y = {}\n", p.x, p.y);
        Ok(Strings)
    }
}
