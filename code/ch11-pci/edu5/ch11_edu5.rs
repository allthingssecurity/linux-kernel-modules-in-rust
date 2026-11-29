// SPDX-License-Identifier: GPL-2.0
//! Chapter 11, step 5: DMA. edu copies a message from a buffer in RAM
//! into its own memory and back, and interrupts us after each copy.
use kernel::{
    device::{Bound, Core, Device},
    devres::Devres,
    dma::{CoherentAllocation, Device as _, DmaMask},
    io::{poll::read_poll_timeout, Io},
    irq::{self, IrqReturn},
    pci,
    prelude::*,
    sync::{
        aref::ARef,
        atomic::{Acquire, Atomic, Relaxed, Release},
        Arc,
    },
    time::{Delta, Instant, Monotonic},
};

// QEMU's vendor ID. Linux's pci_ids.h has no name for 0x1234, so the
// kernel crate's `pci::Vendor` has none either: we match on the class
// and check vendor and device in probe.
const EDU_VENDOR: u16 = 0x1234;
const EDU_DEVICE: u16 = 0x11e8;
// Base class 0x00, subclass 0xff, interface 0x00: what edu reports.
const EDU_CLASS: u32 = 0x00ff00;

/// Register offsets in BAR0 (QEMU docs/specs/edu.rst).
mod regs {
    pub(crate) const ID: usize = 0x00;
    pub(crate) const LIVENESS: usize = 0x04;
    pub(crate) const FACT: usize = 0x08;
    pub(crate) const STATUS: usize = 0x20;
    /// STATUS bit 7: raise an interrupt when the factorial is done.
    pub(crate) const STATUS_IRQ: u32 = 0x80;
    pub(crate) const IRQ_STATUS: usize = 0x24;
    pub(crate) const IRQ_RAISE: usize = 0x60;
    pub(crate) const IRQ_ACK: usize = 0x64;
    /// The value edu puts in IRQ_STATUS when a factorial is done.
    pub(crate) const FACT_IRQ: u32 = 0x01;
    // The DMA registers take 64-bit values.
    pub(crate) const DMA_SRC: usize = 0x80;
    pub(crate) const DMA_DST: usize = 0x88;
    pub(crate) const DMA_COUNT: usize = 0x90;
    pub(crate) const DMA_CMD: usize = 0x98;
    pub(crate) const CMD_START: u64 = 0x1;
    /// Direction bit set: from edu to RAM. Clear: from RAM to edu.
    pub(crate) const CMD_TO_RAM: u64 = 0x2;
    pub(crate) const CMD_IRQ: u64 = 0x4;
    /// The value edu puts in IRQ_STATUS when a transfer is done.
    pub(crate) const DMA_IRQ: u32 = 0x100;
    /// End of the registers we use: the size we check offsets against.
    pub(crate) const END: usize = 0xa0;
}

/// BAR0, mapped. Offsets below `regs::END` are checked at compile time.
type Bar0 = pci::Bar<{ regs::END }>;

/// edu drops address bits above 28 unless QEMU is told otherwise
/// (`-device edu,dma_mask=...`), so we promise the kernel no more.
const DMA_BITS: u32 = 28;
/// edu's 4 KiB buffer, at this address in the device's own space.
const EDU_BUF: u64 = 0x40000;
const MSG: &[u8] = b"ch11: from RAM to edu and back";

kernel::pci_device_table!(
    PCI_TABLE,
    MODULE_PCI_TABLE,
    <Edu as pci::Driver>::IdInfo,
    [(pci::DeviceId::from_class(EDU_CLASS, 0xffffff), ())]
);

/// The interrupt handler's state, shared with process context.
struct EduIrq {
    bar: Arc<Devres<Bar0>>,
    /// Interrupts handled so far.
    count: Atomic<u32>,
    /// The IRQ_STATUS value the last interrupt carried.
    last: Atomic<u32>,
}

impl irq::Handler for EduIrq {
    // Runs in hard interrupt context: no sleeping, no allocation.
    fn handle(&self, dev: &Device<Bound>) -> IrqReturn {
        let Ok(bar) = self.bar.access(dev) else {
            return IrqReturn::None;
        };
        let status = bar.read32(regs::IRQ_STATUS);
        if status == 0 {
            return IrqReturn::None; // a shared line, not ours
        }
        // Until we acknowledge, edu keeps the interrupt raised.
        bar.write32(status, regs::IRQ_ACK);
        self.last.store(status, Relaxed);
        self.count.fetch_add(1, Release);
        IrqReturn::Handled
    }
}

#[pin_data(PinnedDrop)]
struct Edu {
    #[pin]
    irq: irq::Registration<EduIrq>,
    bar: Arc<Devres<Bar0>>,
    buf: CoherentAllocation<u8>,
    pdev: ARef<pci::Device>,
}

impl pci::Driver for Edu {
    type IdInfo = ();
    const ID_TABLE: pci::IdTable<()> = &PCI_TABLE;

    fn probe(
        pdev: &pci::Device<Core>,
        _info: &(),
    ) -> impl PinInit<Self, Error> {
        pin_init::pin_init_scope(move || {
            // The class matches more than edu; turn the others down.
            if pdev.vendor_id().as_raw() != EDU_VENDOR
                || pdev.device_id() != EDU_DEVICE
            {
                dev_info!(pdev, "probe: not edu, ENODEV\n");
                return Err(ENODEV);
            }
            pdev.enable_device_mem()?;
            // An MSI is a memory write by the device. Without bus
            // mastering it never arrives, and probe times out.
            pdev.set_master();
            let mask = DmaMask::new::<DMA_BITS>();
            // SAFETY: Nothing else allocates or maps DMA memory for this
            // device while probe runs.
            unsafe { pdev.dma_set_mask_and_coherent(mask)? };
            // One page that both the CPU and edu can reach.
            let mut buf = CoherentAllocation::<u8>::alloc_coherent(
                pdev.as_ref(),
                4096,
                GFP_KERNEL,
            )?;
            // The handler needs the BAR too, so the mapping is shared.
            let bar = Arc::pin_init(
                pdev.iomap_region_sized::<{ regs::END }>(0, c"ch11_edu5"),
                GFP_KERNEL,
            )?;
            // edu offers MSI and INTx; the kernel tries MSI-X, MSI, INTx.
            let vectors = pdev.alloc_irq_vectors(1, 1, pci::IrqTypes::all())?;
            // A plain value is not an initialiser; a `Result` is.
            let handler = Ok::<_, Error>(EduIrq {
                bar: bar.clone(),
                count: Atomic::new(0),
                last: Atomic::new(0),
            });
            Ok(try_pin_init!(Self {
                irq <- pdev.request_irq(
                    *vectors.start(),
                    irq::Flags::SHARED,
                    c"ch11_edu5",
                    handler,
                ),
                // Here `irq` is the field we just initialised.
                _: {
                    let io = bar.access(pdev.as_ref())?;
                    check_card(pdev, io)?;
                    test_irq(pdev, io, irq.handler())?;
                    test_dma(pdev, io, irq.handler(), &mut buf)?;
                },
                bar,
                buf,
                pdev: pdev.into(),
            }))
        })
    }
}

/// Reads the identification register and runs the liveness check.
fn check_card(pdev: &pci::Device<Core>, bar: &Bar0) -> Result {
    let id = bar.read32(regs::ID);
    if id & 0xff != 0xed {
        dev_err!(pdev, "id {id:#010x}: not an edu device\n");
        return Err(ENODEV);
    }
    let (major, minor) = (id >> 24, (id >> 16) & 0xff);
    dev_info!(pdev, "id {id:#010x}: edu version {major}.{minor}\n");
    for v in [0, 0x1234_5678] {
        bar.write32(v, regs::LIVENESS);
        let back = bar.read32(regs::LIVENESS);
        dev_info!(pdev, "liveness: wrote {v:#010x}, read {back:#010x}\n");
        if back != !v {
            return Err(EIO);
        }
    }
    Ok(())
}

/// Waits until the handler has run once more than `before`.
fn wait_irq(h: &EduIrq, before: u32, timeout: Delta) -> Result<u32> {
    read_poll_timeout(
        || Ok(h.count.load(Acquire)),
        |n| *n != before,
        Delta::from_micros(10),
        timeout,
    )?;
    Ok(h.last.load(Relaxed))
}

fn test_irq(pdev: &pci::Device<Core>, bar: &Bar0, h: &EduIrq) -> Result {
    // 1. Raise one by hand: edu ORs the value into IRQ_STATUS.
    let before = h.count.load(Acquire);
    bar.write32(0xc0de, regs::IRQ_RAISE);
    let got = wait_irq(h, before, Delta::from_millis(100))?;
    let left = bar.read32(regs::IRQ_STATUS);
    dev_info!(pdev, "irq: raised 0xc0de, saw {got:#x}, left {left:#x}\n");
    // 2. Let the factorial unit raise one when it is done.
    bar.write32(regs::STATUS_IRQ, regs::STATUS);
    let before = h.count.load(Acquire);
    bar.write32(10, regs::FACT);
    let got = wait_irq(h, before, Delta::from_millis(100))?;
    if got != regs::FACT_IRQ {
        return Err(EIO);
    }
    let fact = bar.read32(regs::FACT);
    let n = h.count.load(Acquire);
    dev_info!(pdev, "irq: 10! = {fact}, interrupt {got:#x}, {n} so far\n");
    Ok(())
}

/// Programs one transfer and waits for edu's "done" interrupt.
fn transfer(bar: &Bar0, h: &EduIrq, src: u64, dst: u64, cmd: u64) -> Result {
    bar.write64(src, regs::DMA_SRC);
    bar.write64(dst, regs::DMA_DST);
    bar.write64(MSG.len() as u64, regs::DMA_COUNT);
    let before = h.count.load(Acquire);
    bar.write64(regs::CMD_START | regs::CMD_IRQ | cmd, regs::DMA_CMD);
    // edu starts a transfer from a timer, 100 ms after the command.
    if wait_irq(h, before, Delta::from_secs(1))? != regs::DMA_IRQ {
        return Err(EIO);
    }
    Ok(())
}

fn test_dma(
    pdev: &pci::Device<Core>,
    bar: &Bar0,
    h: &EduIrq,
    buf: &mut CoherentAllocation<u8>,
) -> Result {
    let ram = buf.dma_handle();
    // SAFETY: edu is not using `buf`: no transfer has been started.
    unsafe { buf.write(MSG, 0)? };
    let t0 = Instant::<Monotonic>::now();
    transfer(bar, h, ram, EDU_BUF, 0)?;
    let t1 = Instant::<Monotonic>::now();
    // Back into the second half of the page, so we know edu wrote it.
    transfer(bar, h, EDU_BUF, ram + 2048, regs::CMD_TO_RAM)?;
    let t2 = Instant::<Monotonic>::now();
    // SAFETY: Both transfers are done: edu raised DMA_IRQ after each.
    let back = unsafe { buf.as_slice(2048, MSG.len())? };
    if back != MSG {
        return Err(EIO);
    }
    let text = core::str::from_utf8(back).map_err(|_| EIO)?;
    let (a, b) = ((t1 - t0).as_millis(), (t2 - t1).as_millis());
    dev_info!(pdev, "dma: buffer at bus address {ram:#x}\n");
    dev_info!(pdev, "dma: to edu {a} ms, back {b} ms: \"{text}\"\n");
    Ok(())
}

#[pinned_drop]
impl PinnedDrop for Edu {
    fn drop(self: Pin<&mut Self>) {
        dev_info!(self.pdev, "remove\n");
    }
}

kernel::module_pci_driver! {
    type: Edu,
    name: "ch11_edu5",
    authors: ["kmod-book"],
    description: "Chapter 11 step 5: DMA",
    license: "GPL",
}
