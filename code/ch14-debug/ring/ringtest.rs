// SPDX-License-Identifier: GPL-2.0
//! A ring that keeps the newest N records (rlog's core), with KUnit tests
//! that run when the module loads.
use kernel::prelude::*;

module! {
    type: RingTest,
    name: "ringtest",
    authors: ["kmod-book"],
    description: "a ring buffer and its KUnit tests",
    license: "GPL",
}

/// Keeps the newest `N` values; pushing into a full ring drops the oldest.
pub struct Ring<const N: usize> {
    slots: [u32; N],
    head: usize, // next slot to write
    len: usize,
}

impl<const N: usize> Ring<N> {
    /// Creates an empty ring.
    pub const fn new() -> Self {
        Ring {
            slots: [0; N],
            head: 0,
            len: 0,
        }
    }

    /// Appends `v`, overwriting the oldest value when the ring is full.
    pub fn push(&mut self, v: u32) {
        #[cfg(ring_bug)]
        if self.len == N {
            return; // the bug: a full ring drops the newest value
        }
        self.slots[self.head] = v;
        self.head = (self.head + 1) % N;
        self.len = (self.len + 1).min(N);
    }

    /// Removes and returns the oldest value.
    pub fn pop(&mut self) -> Option<u32> {
        if self.len == 0 {
            return None;
        }
        let tail = (self.head + N - self.len) % N;
        self.len -= 1;
        Some(self.slots[tail])
    }

    /// Returns the number of values in the ring.
    pub fn len(&self) -> usize {
        self.len
    }
}

struct RingTest;

impl kernel::Module for RingTest {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        Ok(RingTest)
    }
}

#[kunit_tests(ringtest)]
mod tests {
    use super::Ring;

    #[test]
    fn empty_ring_pops_nothing() {
        let mut r = Ring::<4>::new();
        assert_eq!(r.pop(), None);
        assert_eq!(r.len(), 0);
    }

    #[test]
    fn pops_oldest_first() {
        let mut r = Ring::<4>::new();
        r.push(1);
        r.push(2);
        assert_eq!(r.pop(), Some(1));
        assert_eq!(r.pop(), Some(2));
        assert_eq!(r.pop(), None);
    }

    #[test]
    fn full_ring_keeps_newest() {
        let mut r = Ring::<3>::new();
        for v in 1..=5 {
            r.push(v);
        }
        assert_eq!(r.len(), 3);
        assert_eq!(r.pop(), Some(3));
        assert_eq!(r.pop(), Some(4));
        assert_eq!(r.pop(), Some(5));
    }

    #[test]
    fn wraps_many_times() {
        let mut r = Ring::<3>::new();
        for v in 0..1000 {
            r.push(v);
            assert_eq!(r.pop(), Some(v));
        }
    }
}
