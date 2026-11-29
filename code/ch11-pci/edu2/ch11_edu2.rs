// SPDX-License-Identifier: GPL-2.0
//! Chapter 11, step 2: enable edu, map BAR0, read the identification
//! register and run the liveness check.
use kernel::{
    device::Core, devres::Devres, io::Io, pci, prelude::*, sync::aref::ARef,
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
    /// End of the registers we use: the size we check offsets against.
    pub(crate) const END: usize = 0x08;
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
                    c"ch11_edu2",
                ),
                // Here `bar` is the field we just initialised.
                _: {
                    check_card(pdev, bar.access(pdev.as_ref())?)?;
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

#[pinned_drop]
impl PinnedDrop for Edu {
    fn drop(self: Pin<&mut Self>) {
        dev_info!(self.pdev, "remove\n");
    }
}

kernel::module_pci_driver! {
    type: Edu,
    name: "ch11_edu2",
    authors: ["kmod-book"],
    description: "Chapter 11 step 2: map BAR0, id and liveness",
    license: "GPL",
}
