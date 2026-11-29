# War stories, chapter 10 (knest1, building for 7.0.0-44-generic, 2026-11-29)

## try_pin_init! fields shadow the probe's arguments

First build of ch10_plat. probe() initialised `pdev: pdev.into()` and
`part` first, then `_aux <- auxiliary::Registration::new(pdev.as_ref(), c"part", part, ...)`.
Inside `try_pin_init!`, every field that is already initialised is in
scope under its own name, as `&mut` to the new value. So `pdev` was no
longer the `&platform::Device<Core>` argument but `&mut ARef<platform::Device>`
(a `Device<Normal>`), and `part` was `&mut u32`:

```
error[E0308]: arguments to this function are incorrect
  --> ch10_plat.rs:57:21
   |
57 |             _aux <- auxiliary::Registration::new(
   |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
...
60 |                 part,
   |                 ---- expected `u32`, found `&mut u32`
   |
note: expected `&Device<Bound>`, found `&Device`
  --> ch10_plat.rs:58:17
   |
58 |                 pdev.as_ref(),
   |                 ^^^^^^^^^^^^^
   = note: expected reference `&kernel::device::Device<kernel::device::Bound>`
              found reference `&kernel::device::Device<kernel::device::Normal>`
```

Fix: initialise `_aux` first and the plain fields last (the kernel's
samples/rust/rust_driver_pci.rs puts `pdev: pdev.into()` last for the
same reason). The type system caught it: the Normal context cannot be
passed where a Bound device is required.
