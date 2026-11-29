// SPDX-License-Identifier: GPL-2.0
//! rblk: a RAM-backed block device on the kernel's multi-queue block layer.

use core::ptr;
use kernel::{
    bindings,
    block::mq::{
        self,
        gen_disk::{GenDisk, GenDiskBuilder},
        Operations, TagSet,
    },
    new_mutex, new_spinlock,
    page::{Page, PAGE_SIZE},
    prelude::*,
    sync::{aref::ARef, Arc, ArcBorrow, Mutex, SpinLock},
};

module! {
    type: RblkModule,
    name: "rblk",
    authors: ["kmod-book"],
    description: "RAM-backed block device (chapter 12)",
    license: "GPL",
    params: {
        size_mib: u32 {
            default: 64,
            description: "Disk size in MiB",
        },
        queues: u32 {
            default: 1,
            description: "Number of hardware queues",
        },
        depth: u32 {
            default: 256,
            description: "Requests in flight per queue",
        },
        copy: u32 {
            default: 1,
            description: "0: complete requests without moving data",
        },
    },
}

/// The disk's contents: one page per 4 KiB, allocated at load time.
#[pin_data]
struct Store {
    copy: bool,
    // One lock for the whole disk, as null_blk takes `nullb->lock`.
    #[pin]
    pages: SpinLock<KVVec<Page>>,
}

struct Rblk;

#[pin_data]
struct RblkModule {
    // `GenDisk` is `Send` but not `Sync`; a module must be both.
    #[pin]
    disk: Mutex<GenDisk<Rblk>>,
}

impl kernel::InPlaceModule for RblkModule {
    fn init(_module: &'static ThisModule) -> impl PinInit<Self, Error> {
        let disk = new_disk();
        try_pin_init!(Self {
            disk <- new_mutex!(disk?),
        })
    }
}

fn new_disk() -> Result<GenDisk<Rblk>> {
    let mib = *module_parameters::size_mib.value();
    let queues = *module_parameters::queues.value();
    let depth = *module_parameters::depth.value();
    let npages = (mib as usize) << (20 - bindings::PAGE_SHIFT);

    let mut pages = KVVec::with_capacity(npages, GFP_KERNEL)?;
    for _ in 0..npages {
        pages.push(Page::alloc_page(GFP_KERNEL | __GFP_ZERO)?, GFP_KERNEL)?;
    }
    let store = Arc::pin_init(
        pin_init!(Store {
            copy: *module_parameters::copy.value() != 0,
            pages <- new_spinlock!(pages),
        }),
        GFP_KERNEL,
    )?;

    let tagset = Arc::pin_init(TagSet::new(queues, depth, 1), GFP_KERNEL)?;
    let disk = GenDiskBuilder::new()
        .capacity_sectors(u64::from(mib) << 11)
        .logical_block_size(4096)?
        .physical_block_size(4096)?
        .build(fmt!("rblk0"), tagset, store)?;
    pr_info!("rblk0: {mib} MiB, {queues} queue(s) of {depth}\n");
    Ok(disk)
}

/// Copies `len` bytes between the disk at byte `pos` and `buf`.
///
/// # Safety
///
/// `buf` must be valid for reads and writes of `len` bytes.
unsafe fn copy(
    store: &[Page],
    mut pos: usize,
    buf: *mut u8,
    len: usize,
    write: bool,
) -> Result {
    let mut done = 0;
    while done < len {
        let (idx, off) = (pos / PAGE_SIZE, pos % PAGE_SIZE);
        let n = (len - done).min(PAGE_SIZE - off);
        let page = store.get(idx).ok_or(EIO)?;
        // SAFETY: The caller guarantees `buf` is valid for `len` bytes, and
        // `done + n <= len`. The caller holds the store's lock, so nobody
        // else reads or writes `page` while we copy.
        unsafe {
            let b = buf.add(done);
            if write {
                page.write_raw(b, off, n)?
            } else {
                page.read_raw(b, off, n)?
            }
        }
        done += n;
        pos += n;
    }
    Ok(())
}

/// Walks the request's bios one page-sized piece at a time, like C's
/// `rq_for_each_segment()`, which is a macro and so has no binding.
fn transfer(store: &[Page], rq: &mq::Request<Rblk>) -> Result {
    let rq = ptr::from_ref(rq).cast::<bindings::request>();
    // SAFETY: `Request` is `repr(transparent)` over `struct request`, and
    // the driver owns the request until it ends it.
    let (flags, sector, mut bio) =
        unsafe { ((*rq).cmd_flags, (*rq).__sector, (*rq).bio) };
    let write = match flags & ((1 << bindings::REQ_OP_BITS) - 1) {
        bindings::req_op_REQ_OP_READ => false,
        bindings::req_op_REQ_OP_WRITE => true,
        // The kernel crate's `code` module has no EOPNOTSUPP.
        _ => return Err(Error::from_errno(-(bindings::EOPNOTSUPP as i32))),
    };
    let mut pos = (sector as usize) << 9;
    while !bio.is_null() {
        // SAFETY: The bios of a request we own stay valid until we end it.
        // We copy the iterator, so the bio itself is left unchanged.
        let (vecs, mut it) = unsafe { ((*bio).bi_io_vec, (*bio).bi_iter) };
        while it.bi_size > 0 {
            // SAFETY: While `bi_size > 0`, `bi_idx` indexes a valid bvec.
            let bv = unsafe { &*vecs.add(it.bi_idx as usize) };
            let off = (bv.bv_offset + it.bi_bvec_done) as usize;
            let left = (bv.bv_len - it.bi_bvec_done).min(it.bi_size);
            let len = (left as usize).min(PAGE_SIZE - off % PAGE_SIZE);
            // SAFETY: A bvec may span several pages; their `struct page`s
            // are contiguous, so this stays inside the bvec.
            let page = unsafe { bv.bv_page.add(off / PAGE_SIZE) };
            // SAFETY: `page` belongs to the bio, which we own for now.
            let base = unsafe { bindings::kmap_local_page(page) }.cast::<u8>();
            // SAFETY: `base` maps a whole page and
            // `off % PAGE_SIZE + len <= PAGE_SIZE`.
            let res = unsafe {
                copy(store, pos, base.add(off % PAGE_SIZE), len, write)
            };
            // SAFETY: `base` came from `kmap_local_page` above, and `copy`
            // has undone its own mappings, so this is the newest one.
            unsafe { bindings::kunmap_local(base.cast()) };
            res?;
            pos += len;
            it.bi_size -= len as u32;
            it.bi_bvec_done += len as u32;
            if it.bi_bvec_done == bv.bv_len {
                it.bi_idx += 1;
                it.bi_bvec_done = 0;
            }
        }
        // SAFETY: As above, the request's bio chain is ours to read.
        bio = unsafe { (*bio).bi_next };
    }
    Ok(())
}

#[vtable]
impl Operations for Rblk {
    type QueueData = Arc<Store>;

    fn queue_rq(
        store: ArcBorrow<'_, Store>,
        rq: ARef<mq::Request<Self>>,
        _is_last: bool,
    ) -> Result {
        if store.copy {
            transfer(&store.pages.lock(), &rq)?;
        }
        // `end_ok` fails only if someone else holds a reference to the
        // request. Then dropping ours and returning an error makes the
        // block layer end it with an I/O error instead of hanging.
        mq::Request::end_ok(rq).map_err(|_| EIO)
    }

    fn commit_rqs(_store: ArcBorrow<'_, Store>) {}

    // Only called for requests passed to `Request::complete`; we end every
    // request in `queue_rq`.
    fn complete(rq: ARef<mq::Request<Self>>) {
        let _ = mq::Request::end_ok(rq);
    }
}
