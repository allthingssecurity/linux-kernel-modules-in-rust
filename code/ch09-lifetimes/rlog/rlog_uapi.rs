// SPDX-License-Identifier: GPL-2.0
//! rlog's user-space interface: the ioctl numbers and the stats struct.
//! tools/src/bin/rlogctl.rs repeats these definitions for user space; the
//! sizes are checked at build time on both sides.

use kernel::ioctl::{_IO, _IOR, _IOW};
use kernel::transmute::AsBytes;

/// The ioctl type byte. ioctl-number.rst lists no driver for 0xC1.
const RLOG_IOC_TYPE: u32 = 0xC1;

/// What `RLOG_IOC_STATS` copies out. Only fixed-size fields, the 64-bit
/// ones first, so the layout is the same for 32-bit and 64-bit programs
/// and there is no padding that could leak kernel memory.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct RlogStats {
    pub(crate) written: u64,
    pub(crate) overwritten: u64,
    pub(crate) cleared: u64,
    pub(crate) in_ring: u32,
    pub(crate) limit: u32,
    pub(crate) slots: u32,
    pub(crate) readers_waiting: u32,
}

const _: () = assert!(core::mem::size_of::<RlogStats>() == 40);

// SAFETY: `RlogStats` is `repr(C)`, made of integers only, and has no
// padding (40 bytes = 3 * 8 + 4 * 4, asserted above), so every byte of a
// value is initialized.
unsafe impl AsBytes for RlogStats {}

/// Throw away every record. Returns how many there were.
pub(crate) const RLOG_IOC_CLEAR: u32 = _IO(RLOG_IOC_TYPE, 1);
/// Copy an `RlogStats` to the pointer in the argument.
pub(crate) const RLOG_IOC_STATS: u32 = _IOR::<RlogStats>(RLOG_IOC_TYPE, 2);
/// Keep at most N records (a `u32` at the pointer), 1 to the ring's slots.
pub(crate) const RLOG_IOC_SET_LIMIT: u32 = _IOW::<u32>(RLOG_IOC_TYPE, 3);
