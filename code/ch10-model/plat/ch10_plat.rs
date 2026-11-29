// SPDX-License-Identifier: GPL-2.0
//! A platform driver. It binds to devices named "ch10_plat" (made by
//! ch10_pdev) and to the ACPI device LNUXC010 (described by a table we
//! hand to QEMU), and lends one auxiliary device to ch10_aux per device.
use kernel::{
    acpi, auxiliary,
    device::Core,
    devres::Devres,
    platform,
    prelude::*,
    sync::{
        aref::ARef,
        atomic::{Atomic, Relaxed},
    },
};

const MODULE_NAME: &CStr = <LocalModule as kernel::ModuleMetadata>::NAME;

/// What the matching ID table entry tells probe.
struct Info {
    source: &'static str,
}

kernel::acpi_device_table!(
    ACPI_TABLE,
    MODULE_ACPI_TABLE,
    <Ch10Plat as platform::Driver>::IdInfo,
    [(acpi::DeviceId::new(c"LNUXC010"), Info { source: "ACPI" })]
);

// Auxiliary devices are named "ch10_plat.part.<id>"; ids must be unique.
static NEXT_PART: Atomic<u32> = Atomic::new(0);

#[pin_data(PinnedDrop)]
struct Ch10Plat {
    pdev: ARef<platform::Device>,
    part: u32,
    #[pin]
    _aux: Devres<auxiliary::Registration>,
}

impl platform::Driver for Ch10Plat {
    type IdInfo = Info;
    const ACPI_ID_TABLE: Option<acpi::IdTable<Info>> = Some(&ACPI_TABLE);

    fn probe(
        pdev: &platform::Device<Core>,
        info: Option<&Info>,
    ) -> impl PinInit<Self, Error> {
        // No table entry matched: the platform bus matched the name.
        let how = info.map_or("name", |i| i.source);
        let part = NEXT_PART.fetch_add(1, Relaxed);
        dev_info!(pdev, "probe: matched by {how}, lending part {part}\n");
        // Fields set earlier shadow `pdev` and `part` in this macro, so
        // the registration goes first (see the chapter's war story).
        try_pin_init!(Self {
            _aux <- auxiliary::Registration::new(
                pdev.as_ref(),
                c"part",
                part,
                MODULE_NAME,
            ),
            pdev: pdev.into(),
            part,
        })
    }

    fn unbind(pdev: &platform::Device<Core>, this: Pin<&Self>) {
        dev_info!(pdev, "unbind: part {} still registered\n", this.part);
    }
}

#[pinned_drop]
impl PinnedDrop for Ch10Plat {
    fn drop(self: Pin<&mut Self>) {
        dev_info!(self.pdev, "drop: private data freed\n");
    }
}

kernel::module_platform_driver! {
    type: Ch10Plat,
    name: "ch10_plat",
    authors: ["kmod-book"],
    description: "Chapter 10: a platform driver",
    license: "GPL",
}
