// SPDX-License-Identifier: GPL-2.0
//! Chapter 11, step 3: the factorial unit, polled.
use kernel::{
    device::Core,
    devres::Devres,
    io::{poll::read_poll_timeout, Io},
    pci,
    prelude::*,
    sync::aref::ARef,
    time::Delta,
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
    /// STATUS bit 0: the factorial unit is busy.
    pub(crate) const STATUS_BUSY: u32 = 0x01;
    /// End of the registers we use: the size we check offsets against.
    pub(crate) const END: usize = 0x24;
}

/// BAR0, mapped. Offsets below `regs::END` are checked at compile time.
type Bar0 = pci::Bar<{ regs::END }>;

kernel::pci_device_table!(
    PCI_TABLE,
    MODULE_PCI_TABLE,
    <Edu as pci::Driver>::IdInfo,
    [(pci::DeviceId::from_class(EDU_CLASS, 0xffffff), ())]
);

#[pin_data(PinnedDrop)]
struct Edu {
    #[pin]
    bar: Devres<Bar0>,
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
            Ok(try_pin_init!(Self {
                bar <- pdev.iomap_region_sized::<{ regs::END }>(
                    0,
                    c"ch11_edu3",
                ),
                // Here `bar` is the field we just initialised.
                _: {
                    let bar = bar.access(pdev.as_ref())?;
                    check_card(pdev, bar)?;
                    for n in [5, 10, 12, 13] {
                        show_factorial(pdev, bar, n)?;
                    }
                },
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

/// Asks the device for n! and waits for the busy bit to clear.
fn factorial(bar: &Bar0, n: u32) -> Result<u32> {
    bar.write32(n, regs::FACT);
    read_poll_timeout(
        || Ok(bar.read32(regs::STATUS)),
        |s| s & regs::STATUS_BUSY == 0,
        Delta::from_micros(10),
        Delta::from_millis(100),
    )?;
    Ok(bar.read32(regs::FACT))
}

fn show_factorial(pdev: &pci::Device<Core>, bar: &Bar0, n: u32) -> Result {
    let got = factorial(bar, n)?;
    // The device multiplies in 32 bits and wraps; we check, and
    // CONFIG_RUST_OVERFLOW_CHECKS=y would panic on a plain `*`.
    match (1..=n).try_fold(1u32, |acc, k| acc.checked_mul(k)) {
        Some(want) if want == got => dev_info!(pdev, "{n}! = {got}\n"),
        Some(want) => {
            dev_err!(pdev, "{n}! = {got}, expected {want}\n");
            return Err(EIO);
        }
        None => dev_info!(pdev, "{n}! = {got} (wrapped: {n}! > u32::MAX)\n"),
    }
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
    name: "ch11_edu3",
    authors: ["kmod-book"],
    description: "Chapter 11 step 3: the factorial unit",
    license: "GPL",
}
