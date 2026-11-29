# War stories, chapter 11 (knest1 n2-standard-2, guest 7.0.0-44-generic in vng 1.22, QEMU 8.2.2, 2026-11-29)

## 1. No name for QEMU's vendor ID

QEMU's edu device is 1234:11e8. The kernel crate's `pci::Vendor` is
`pub struct Vendor(u16)` with a private field; its constructor
`Vendor::from_raw` is `pub(super)`, and the public constants come from
`bindings::PCI_VENDOR_ID_*`, i.e. from include/linux/pci_ids.h, which has no
entry for 0x1234 (it has PCI_SUBDEVICE_ID_QEMU 0x1100, a subsystem ID under
Red Hat's vendor). `pci::DeviceId`'s field is private too, and its three
constructors (from_id, from_class, from_class_and_vendor) all take a `Vendor`
or only a class. So a Rust driver cannot write a table entry for 1234:11e8.
Checked at v7.0, 7.0.14 (rust/kernel/pci* identical) and torvalds/linux master
(7.4-rc4, rust/kernel/pci/id.rs still has `pub(super) fn from_raw`).
pci_ids.h says "Do not add new entries to this file unless the definitions are
shared between multiple drivers"; in C, drivers/gpu/drm/tiny/bochs.c writes
`.vendor = 0x1234` as a literal. Workaround: match class 0x00ff00 and check
the IDs in probe. Cost: QEMU's pci-testdev (1b36:0005) has the same class and
reaches our probe too (results/raw/ch11-testdev.txt).

## 2. A plain value is not an initialiser

First build of ch11_edu4 passed the handler struct by value to
`pci::Device::request_irq(.., handler: impl PinInit<T, Error>)`:

```
error[E0277]: the trait bound `EduIrq: pin_init::PinInit<_, kernel::error::Error>` is not satisfied
   --> ch11_edu4.rs:125:21
...
    = help: the following other types implement trait `pin_init::PinInit<T, E>`:
              `AlwaysFail<T>` implements `pin_init::PinInit<T, ()>`
              `ChainInit<I, F, T, E>` implements `pin_init::PinInit<T, E>`
              `ChainPinInit<I, F, T, E>` implements `pin_init::PinInit<T, E>`
              `core::result::Result<T, E>` implements `pin_init::PinInit<T, E>`
```

Fix: `Ok::<_, Error>(EduIrq { .. })`; a `Result<T, E>` is an initialiser.

## 3. The interrupt that never came: probe failed with error -110

ch11_edu4 as first written called `enable_device_mem()` but not
`set_master()`, allocated one vector with `IrqTypes::all()` (the kernel picks
MSI for edu), raised an interrupt by writing 0x60, and waited 100 ms for the
handler. Output in the guest:

```
ch11_edu4 0000:00:0a.0: id 0x010000ed: edu version 1.0
ch11_edu4 0000:00:0a.0: liveness: wrote 0x00000000, read 0xffffffff
ch11_edu4 0000:00:0a.0: liveness: wrote 0x12345678, read 0xedcba987
ch11_edu4 0000:00:0a.0: probe with driver ch11_edu4 failed with error -110
```

-110 is ETIMEDOUT from read_poll_timeout: the handler never ran. Cause: an MSI
is a memory write from the device to the interrupt controller's address, and a
PCI device may only write memory when Bus Master Enable (COMMAND bit 2) is set.
QEMU drops the write otherwise. Proof, two variants of the same module in one
guest (the experiment script is not part of the book's code):

- INTx only (`IrqTypes::default().with(IrqType::Intx)`), no set_master: works,
  COMMAND stays 0x0103, /proc/interrupts shows IO-APIC 10-fasteoi.
- IrqTypes::all() (MSI) plus `pdev.set_master()`: works, COMMAND 0x0507 (bus
  master, plus INTx disabled by the MSI setup), /proc/interrupts shows
  PCI-MSI-0000:00:0a.0.

```
ch11_xintx 0000:00:0a.0: id 0x010000ed: edu version 1.0
ch11_xintx 0000:00:0a.0: liveness: wrote 0x00000000, read 0xffffffff
ch11_xintx 0000:00:0a.0: liveness: wrote 0x12345678, read 0xedcba987
ch11_xintx 0000:00:0a.0: irq: raised 0xc0de, saw 0xc0de, left 0x0
ch11_xintx 0000:00:0a.0: irq: 10! = 3628800, interrupt 0x1, 2 so far
 10:          2          0  IO-APIC  10-fasteoi   ch11_xintx
0103
ch11_xintx 0000:00:0a.0: remove
ch11_xmsi_master 0000:00:0a.0: id 0x010000ed: edu version 1.0
ch11_xmsi_master 0000:00:0a.0: liveness: wrote 0x00000000, read 0xffffffff
ch11_xmsi_master 0000:00:0a.0: liveness: wrote 0x12345678, read 0xedcba987
ch11_xmsi_master 0000:00:0a.0: irq: raised 0xc0de, saw 0xc0de, left 0x0
ch11_xmsi_master 0000:00:0a.0: irq: 10! = 3628800, interrupt 0x1, 2 so far
 38:          2          0 PCI-MSI-0000:00:0a.0   0-edge      ch11_xmsi_master
0507
```

## 4. DMA: 100 ms is not enough, and a failed probe frees a buffer the device still owns

ch11_edu5 first waited 100 ms for each DMA interrupt, as for the factorial.
Result: `probe with driver ch11_edu5 failed with error -110`, and COMMAND
read 0x0107 afterwards (bus master still on). Cause: edu does not start a
transfer when the command is written; dma_rw() arms a timer for
"qemu_clock_get_ms(QEMU_CLOCK_VIRTUAL) + 100" and edu_dma_timer() does the copy
(QEMU 8.2.2 hw/misc/edu.c). The working version measures 100 ms each way.
The uglier half: when probe gave up, the CoherentAllocation was dropped
(dma_free_coherent) while the transfer was still queued in the device, and
nothing in the 7.0 kernel crate turned bus mastering off again. The device
may read from, or in the other direction write to, memory the kernel has
already reused. Rust's ownership ends at the CPU; the device is not a Rust
value. Fix used: a 1 s timeout for DMA. A real driver would also stop or
reset the engine on the error path.

## 5. The wrong DMA mask that works until the machine has more memory

Changing DMA_BITS to 64 (edu keeps only 28 address bits by default): in a
1 GiB guest the buffer was at bus address 0x502a000 and all was well. In a
4 GiB guest it was at 0x1041de000; QEMU printed
"EDU: clamping DMA 0x00000001041de000 to 0x00000000041de000!", read from
and wrote to the wrong page, and only our compare noticed (probe failed with
-5). results/raw/ch11-dma-mask.txt.

## 6. An offset outside the declared BAR size does not build

`bar.read32(regs::END)` on a `pci::Bar<{ regs::END }>`: the build_assert! in
IoKnownSize::io_addr_assert cannot be proved, so the call to
rust_build_error stays and modpost fails:
`ERROR: modpost: "rust_build_error" [ch11_xoob.ko] undefined!`
(plus two objtool warnings). The message does not say which line; you find
it by knowing the mechanism. results/raw/ch11-oob-build.txt.
