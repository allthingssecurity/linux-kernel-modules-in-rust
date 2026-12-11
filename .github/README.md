# Linux Kernel Modules in Rust: the code

This is the code for the book **[Linux Kernel Modules in Rust](https://leanpub.com/linuxkernelmodulesinrust)**:
writing drivers with the kernel's own Rust support, tested on a real kernel. Every module first runs on a stock
distribution kernel. Ubuntu's generic 7.0 kernel is built with `CONFIG_RUST=y`, so you write, build and load Rust
modules from chapter 3 without building a kernel. Custom kernels come later, booted in QEMU, for KUnit, KASAN,
lockdep, deliberate crashes and a PCI device that doesn't exist. Most chapters put a C twin next to the Rust module
and compare lines, failure paths, size and speed.

Every program here ran on real Google Cloud VMs. `results/raw/` holds the outputs the book quotes, and
`results/verify/` holds the reruns on fresh VMs, including the free e2-micro.

## What's where

| Folder | Chapter | What it covers |
|---|---|---|
| `code/lab/` | 2 | create, set up, use and delete the lab VMs with `gcloud`; switch a VM to Ubuntu's Rust-enabled kernel |
| `code/kernel/` | 14 | build a 7.0 kernel with Rust, KUnit, KASAN and lockdep for QEMU |
| `code/probe/` | 2 | the smallest module, to check the toolchain |
| `code/ch01-why/` | 1 | why Rust in the kernel: a bug that keeps coming back, and the same design in Rust |
| `code/ch02-lab/` | 2 | the lab: kernel config, toolchain, rust-analyzer, module signing |
| `code/ch03-first/` | 3 | a first module, in Rust and in C |
| `code/ch04-rules/` | 4 | the kernel crate's rules: allocation, errors, C strings |
| `code/ch05-chardev/` | 5 | a character device, `rlog`, and its C twin |
| `code/ch06-locks/` | 6 | locks and shared state, with a benchmark |
| `code/ch07-sleep/` | 7 | sleeping and waking: a condition variable, `O_NONBLOCK`, signals, a timer |
| `code/ch08-controls/` | 8 | controls: module parameters, an ioctl, debugfs and sysfs |
| `code/ch09-lifetimes/` | 9 | lifetimes in the kernel: unload order and use after free |
| `code/ch10-model/` | 10 | the driver model: platform and auxiliary drivers, bind and unbind |
| `code/ch11-pci/` | 11 | a PCI driver for QEMU's `edu` device: MMIO, interrupts, DMA |
| `code/ch12-block/` | 12 | a block device, measured against the C null_blk |
| `code/ch13-real/` | 13 | reading real drivers: Binder, nova-core, Tyr, the PHY drivers, Apple's GPU driver |
| `code/ch14-debug/` | 14 | testing and debugging: KUnit, KASAN, lockdep, oopses, gdb |
| `code/ch15-abstraction/` | 15 | writing a safe abstraction over a C API |
| `code/ch16-cost/` | 16 | what Rust costs: size, speed, build time, the generated code |
| `code/ch17-design/` | 17 | upstream and design: how a patch travels, the kernel's tools, a checklist |
| `results/raw/` | all | the real outputs quoted in the book |
| `results/verify/` | all | reruns on fresh VMs and on the free e2-micro |

## Before you start

- **Your laptop (macOS or Linux):** a terminal, git, and Google's `gcloud` CLI (`brew install --cask gcloud-cli` on
  macOS, Google's apt repository on Ubuntu/Debian, or Cloud Shell, which has both). No Rust and no compiler: modules
  are built on the VM, by the exact rustc that built its kernel.
- **Google Cloud:** an account with billing, a project of your own (`gcloud config set project ...`), and the
  Compute Engine API switched on (`gcloud services enable compute.googleapis.com`). Set a budget alert.
- **The lab VM:** Ubuntu's generic 7.0 kernel with its headers and Rust crates, rustc 1.91 and bindgen 0.65 from
  Ubuntu's packages, gcc, fio, strace, perf and bpftrace, all installed by `code/lab/setup-vm.sh` and
  `code/lab/rust-kernel.sh`. The QEMU chapters add QEMU and virtme-ng on an N2 VM (`code/lab/nest-vm.sh`).

The book's "Before you start" section covers each step and what to delete when you stop. Chapter 2 builds the lab.

## Running the lab

You need a Google Cloud account and `gcloud` (Cloud Shell works). The scripts use the project `gcloud` uses now
unless you set `PROJECT`. Chapter 2 walks through it; in short:

    cd code/lab
    ./free-vm.sh kmod1 && ./setup-vm.sh kmod1 && ./rust-kernel.sh kmod1   # e2-micro on Ubuntu's generic 7.0 kernel
    ./push.sh kmod1 ch03-first
    ./locked.sh kmod1 'sh ~/code/ch03-first/run.sh'
    ./down.sh kmod1                                                       # delete it when you're done

The out-of-tree chapters fit Google's always-free `e2-micro`. Benchmarks use a short-lived `e2-standard-2`, and the
QEMU chapters need an `n2-standard-2` with nested virtualization (`nest-vm.sh`). Those are not free, so delete them
when you stop.

## Notes

- In the outputs, the lab user's name and the Google Cloud project ID have been replaced. Everything else is as it
  came off the VMs.
- The modules are unsigned, so loading one taints the kernel. Run them on a VM you can throw away.
- This is teaching code. It has not been audited; test it before you rely on it.
