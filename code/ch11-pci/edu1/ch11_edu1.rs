// SPDX-License-Identifier: GPL-2.0
//! Chapter 11, step 1: match QEMU's edu device and probe.
use kernel::{device::Core, pci, prelude::*, sync::aref::ARef};

// QEMU's vendor ID. Linux's pci_ids.h has no name for 0x1234, so the
// kernel crate's `pci::Vendor` has none either: we match on the class
// and check vendor and device in probe.
const EDU_VENDOR: u16 = 0x1234;
const EDU_DEVICE: u16 = 0x11e8;
// Base class 0x00, subclass 0xff, interface 0x00: what edu reports.
const EDU_CLASS: u32 = 0x00ff00;

kernel::pci_device_table!(
    PCI_TABLE,
    MODULE_PCI_TABLE,
    <Edu as pci::Driver>::IdInfo,
    [(pci::DeviceId::from_class(EDU_CLASS, 0xffffff), ())]
);

struct Edu {
    pdev: ARef<pci::Device>,
}

impl pci::Driver for Edu {
    type IdInfo = ();
    const ID_TABLE: pci::IdTable<()> = &PCI_TABLE;

    fn probe(
        pdev: &pci::Device<Core>,
        _info: &(),
    ) -> impl PinInit<Self, Error> {
        // The class matches more than edu; turn the others down.
        if pdev.vendor_id().as_raw() != EDU_VENDOR
            || pdev.device_id() != EDU_DEVICE
        {
            dev_info!(pdev, "probe: not edu, ENODEV\n");
            return Err(ENODEV);
        }
        dev_info!(
            pdev,
            "probe: {:?}:{:#06x} rev {:#04x} class {:#08x}\n",
            pdev.vendor_id(),
            pdev.device_id(),
            pdev.revision_id(),
            pdev.pci_class().as_raw(),
        );
        dev_info!(
            pdev,
            "BAR0 at {:#x}, {} KiB\n",
            pdev.resource_start(0)?,
            pdev.resource_len(0)? / 1024,
        );
        Ok(Self { pdev: pdev.into() })
    }
}

impl Drop for Edu {
    fn drop(&mut self) {
        dev_info!(self.pdev, "remove\n");
    }
}

kernel::module_pci_driver! {
    type: Edu,
    name: "ch11_edu1",
    authors: ["kmod-book"],
    description: "Chapter 11 step 1: match and probe edu",
    license: "GPL",
}
