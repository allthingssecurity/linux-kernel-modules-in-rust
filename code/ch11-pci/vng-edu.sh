#!/bin/sh
# Boot Ubuntu's Rust-enabled generic kernel in QEMU with the edu device
# and run one command inside. virtme-ng shares the host's file system
# with the guest (read-only, writes go to a throwaway overlay), so the
# guest sees this folder and the .ko files we built here, and the
# kernel's own modules in /lib/modules/$KVER.
# Usage: ./vng-edu.sh COMMAND [ARGS...]
#   KVER=7.0.0-44-generic   the kernel to boot (/boot/vmlinuz-$KVER)
#   EDU=edu                 the QEMU device, e.g. EDU=edu,dma_mask=0xffffffff
#   MEM=1G                  guest memory
#   EXTRA="-device pci-testdev"   more QEMU options
set -e
KVER=${KVER:-7.0.0-44-generic}
exec vng -r "/boot/vmlinuz-$KVER" --cpus 2 --memory "${MEM:-1G}" \
  --qemu-opts="-device ${EDU:-edu} ${EXTRA:-}" -e "$*"
