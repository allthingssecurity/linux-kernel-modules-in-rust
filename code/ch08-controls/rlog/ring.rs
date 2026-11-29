// SPDX-License-Identifier: GPL-2.0
//! rlog's ring of records: the newest `limit` writes, oldest first.
//! See DESIGN.md for the record format and the read semantics.

use core::fmt::Write;
use kernel::prelude::*;
use kernel::str::{BStr, Formatter};

/// Largest ring the `records` parameter may ask for.
pub(crate) const RECORDS_MAX: usize = 4096;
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

    /// The same line as `format`, for debugfs; odd bytes are escaped.
    pub(crate) fn show(
        &self,
        f: &mut kernel::fmt::Formatter<'_>,
    ) -> kernel::fmt::Result {
        let sec = self.time_ns / 1_000_000_000;
        let nsec = self.time_ns % 1_000_000_000;
        write!(f, "{} {}.{:09} {} ", self.seq, sec, nsec, self.pid)?;
        let data = &self.data[..self.len as usize];
        // BStr has Debug (quoted, escaped) but no Display in 7.0.
        match core::str::from_utf8(data) {
            Ok(text) => writeln!(f, "{text}"),
            Err(_) => writeln!(f, "{:?}", BStr::from_bytes(data)),
        }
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
    /// Records thrown away by `clear`.
    pub(crate) cleared: u64,
    /// How many records the ring keeps, at most `slots.len()`.
    limit: usize,
}

impl Ring {
    /// An empty ring with no memory yet; `alloc` gives it its slots.
    pub(crate) const fn new() -> Ring {
        Ring {
            slots: KVVec::new(),
            next: 0,
            oldest: 0,
            overwritten: 0,
            cleared: 0,
            limit: 0,
        }
    }

    pub(crate) fn alloc(&mut self, records: usize) -> Result {
        self.slots = KVVec::from_elem(Record::EMPTY, records, GFP_KERNEL)?;
        self.limit = records;
        Ok(())
    }

    pub(crate) fn slots(&self) -> usize {
        self.slots.len()
    }

    pub(crate) fn limit(&self) -> usize {
        self.limit
    }

    /// Records in the ring now.
    pub(crate) fn len(&self) -> u64 {
        self.next - self.oldest
    }

    /// Throws away every record; returns how many there were.
    pub(crate) fn clear(&mut self) -> u64 {
        let n = self.len();
        self.oldest = self.next;
        self.cleared += n;
        n
    }

    /// Keeps at most `limit` records. A smaller limit drops the oldest
    /// records at once, counted as overwritten.
    pub(crate) fn set_limit(&mut self, limit: usize) -> Result {
        if limit == 0 || limit > self.slots.len() {
            return Err(EINVAL);
        }
        self.limit = limit;
        let excess = self.len().saturating_sub(limit as u64);
        self.oldest += excess;
        self.overwritten += excess;
        Ok(())
    }

    /// Calls `f` on every record, oldest first, leaving the ring as it is.
    pub(crate) fn for_each(&self, mut f: impl FnMut(&Record) -> bool) {
        let n = self.slots.len() as u64;
        // Without this test rustc emits a call to panic_const_rem_by_zero
        // as the function's last instruction, and objtool, which doesn't
        // know that it never returns, warns (see warstories-ch08.md).
        if n == 0 {
            return;
        }
        let mut seq = self.oldest;
        while seq < self.next {
            if !f(&self.slots[(seq % n) as usize]) {
                return;
            }
            seq += 1;
        }
    }

    pub(crate) fn written(&self) -> u64 {
        self.next
    }

    pub(crate) fn push(&mut self, mut rec: Record) {
        let n = self.slots.len() as u64;
        if n == 0 {
            return;
        }
        // The slot is the sequence number modulo the number of slots; a
        // limit below that only changes when the ring counts as full.
        if self.len() == self.limit as u64 {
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
