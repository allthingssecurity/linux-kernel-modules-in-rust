// SPDX-License-Identifier: GPL-2.0
//! rlog's ring of records: the newest `RECORDS` writes, oldest first.
//! See DESIGN.md for the record format and the read semantics.

use core::fmt::Write;
use kernel::prelude::*;
use kernel::str::Formatter;

/// Slots in the ring. When it is full, a write replaces the oldest record.
pub(crate) const RECORDS: usize = 128;
/// Largest payload of one record, after one trailing newline is removed.
pub(crate) const MAX_PAYLOAD: usize = 256;
/// Largest line a read returns: "seq sec.nsec pid " + payload + "\n".
pub(crate) const LINE_MAX: usize = 64 + MAX_PAYLOAD;

#[derive(Clone, Copy)]
pub(crate) struct Record {
    seq: u64,
    time_ns: i64,
    pid: i32,
    len: u16,
    data: [u8; MAX_PAYLOAD],
}

impl Record {
    const EMPTY: Record = Record {
        seq: 0,
        time_ns: 0,
        pid: 0,
        len: 0,
        data: [0; MAX_PAYLOAD],
    };

    /// A record from `payload` (at most `MAX_PAYLOAD` bytes).
    pub(crate) fn new(time_ns: i64, pid: i32, payload: &[u8]) -> Record {
        let mut r = Record::EMPTY;
        let len = payload.len().min(MAX_PAYLOAD);
        r.data[..len].copy_from_slice(&payload[..len]);
        r.len = len as u16;
        r.time_ns = time_ns;
        r.pid = pid;
        r
    }

    /// Writes the record as one text line into `out`; returns its length.
    pub(crate) fn format(&self, out: &mut [u8; LINE_MAX]) -> usize {
        let sec = self.time_ns / 1_000_000_000;
        let nsec = self.time_ns % 1_000_000_000;
        let mut f = Formatter::new(&mut out[..]);
        // The header needs at most 20 + 1 + 29 + 1 + 11 + 1 = 63 bytes.
        let _ = write!(f, "{} {}.{:09} {} ", self.seq, sec, nsec, self.pid);
        let head = f.bytes_written();
        let len = self.len as usize;
        out[head..head + len].copy_from_slice(&self.data[..len]);
        out[head + len] = b'\n';
        head + len + 1
    }
}

/// The ring. Sequence numbers count every record ever written, so a reader
/// sees overwritten records as a gap in the numbers.
pub(crate) struct Ring {
    slots: KVVec<Record>,
    /// Sequence number the next write gets.
    next: u64,
    /// Sequence number of the oldest record still in the ring.
    oldest: u64,
    pub(crate) overwritten: u64,
}

impl Ring {
    /// An empty ring with no memory yet; `alloc` gives it its slots.
    pub(crate) const fn new() -> Ring {
        Ring {
            slots: KVVec::new(),
            next: 0,
            oldest: 0,
            overwritten: 0,
        }
    }

    pub(crate) fn alloc(&mut self) -> Result {
        self.slots = KVVec::from_elem(Record::EMPTY, RECORDS, GFP_KERNEL)?;
        Ok(())
    }

    /// Gives the memory back. Afterwards the ring is empty and drops writes.
    pub(crate) fn free(&mut self) {
        self.slots = KVVec::new();
        self.oldest = self.next;
    }

    pub(crate) fn written(&self) -> u64 {
        self.next
    }

    pub(crate) fn push(&mut self, mut rec: Record) {
        let n = self.slots.len() as u64;
        if n == 0 {
            return;
        }
        if self.next - self.oldest == n {
            self.oldest += 1;
            self.overwritten += 1;
        }
        rec.seq = self.next;
        self.slots[(self.next % n) as usize] = rec;
        self.next += 1;
    }

    /// The oldest record, left in the ring.
    pub(crate) fn peek(&self) -> Option<&Record> {
        if self.oldest == self.next {
            return None;
        }
        let n = self.slots.len() as u64;
        self.slots.get((self.oldest % n) as usize)
    }

    /// Removes the oldest record.
    pub(crate) fn pop(&mut self) {
        if self.oldest < self.next {
            self.oldest += 1;
        }
    }
}
