#!/bin/sh
# Runs inside the lab VM: switch it to Ubuntu's generic kernel, which is built
# with CONFIG_RUST=y, and install what out-of-tree Rust modules need: the
# kernel's headers, its Rust metadata (linux-lib-rust) and the exact rustc and
# bindgen versions the kernel was built with. Google's own -gcp kernel has
# Rust switched off, so it cannot load a Rust module.
set -e
KVER=${KVER:-7.0.0-44-generic}
export DEBIAN_FRONTEND=noninteractive
sudo apt-get update -qq
sudo -E apt-get install -y -qq \
  "linux-image-$KVER" "linux-modules-$KVER" \
  "linux-headers-$KVER" "linux-lib-rust-$KVER" "linux-tools-$KVER" \
  rustc-1.91 rust-1.91-src rustfmt-1.91 rust-1.91-clippy bindgen-0.65 \
  build-essential kmod dwarves >/dev/null
# Ubuntu bug (7.0 HWE kernels): the headers' rust/ link points to
# ../linux-hwe-7.0-lib-rust-$KVER, but linux-lib-rust installs into
# /usr/src/linux-lib-rust-$KVER. Without the link rustc cannot find the
# kernel's core crate ("can't find crate for `core`").
LINK=$(readlink "/usr/src/linux-headers-$KVER/rust")
if [ ! -e "/usr/src/linux-headers-$KVER/rust" ] && [ -n "$LINK" ]; then
  sudo ln -sfn "linux-lib-rust-$KVER" "/usr/src/$(echo "$LINK" | cut -d/ -f2)"
fi
# QEMU VMs (nest-vm.sh) only boot this kernel inside virtme-ng: NOGRUB=1
# leaves the VM's own boot alone. virtme-ng needs to read the image.
sudo chmod 644 /boot/vmlinuz-*
if [ -n "$NOGRUB" ]; then echo "installed $KVER (GRUB unchanged)"; exit 0; fi
# Boot the generic kernel by default. GRUB would otherwise pick the -gcp
# kernel, whose version (1018) sorts after the generic one (44).
ENTRY="Advanced options for Ubuntu>Ubuntu, with Linux $KVER"
echo "GRUB_DEFAULT=\"$ENTRY\"" |
  sudo tee /etc/default/grub.d/99-rust-kernel.cfg >/dev/null
sudo update-grub >/dev/null 2>&1
echo "installed $KVER; reboot to use it"
