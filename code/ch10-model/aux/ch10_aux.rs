// SPDX-License-Identifier: GPL-2.0
//! An auxiliary driver for the "part" devices that ch10_plat registers,
//! the way nova-drm drives the device nova-core registers.
use kernel::{auxiliary, device::Core, prelude::*, sync::aref::ARef};

kernel::auxiliary_device_table!(
    AUX_TABLE,
    MODULE_AUX_TABLE,
    <Ch10Aux as auxiliary::Driver>::IdInfo,
    [(auxiliary::DeviceId::new(c"ch10_plat", c"part"), ())]
);

#[pin_data(PinnedDrop)]
struct Ch10Aux {
    adev: ARef<auxiliary::Device>,
}

impl auxiliary::Driver for Ch10Aux {
    type IdInfo = ();
    const ID_TABLE: auxiliary::IdTable<()> = &AUX_TABLE;

    fn probe(
        adev: &auxiliary::Device<Core>,
        _info: &(),
    ) -> impl PinInit<Self, Error> {
        // The prefix of this line names the parent: ch10_plat.N or LNUX...
        dev_info!(adev.parent(), "part {} taken by ch10_aux\n", adev.id());
        Ok(Self { adev: adev.into() })
    }
}

#[pinned_drop]
impl PinnedDrop for Ch10Aux {
    fn drop(self: Pin<&mut Self>) {
        dev_info!(self.adev, "drop\n");
    }
}

kernel::module_auxiliary_driver! {
    type: Ch10Aux,
    name: "ch10_aux",
    authors: ["kmod-book"],
    description: "Chapter 10: an auxiliary driver",
    license: "GPL",
}
