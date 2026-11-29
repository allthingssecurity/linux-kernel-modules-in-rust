#!/bin/sh
# Build, then boot 7.0.0-44-generic in QEMU (virtme-ng) with our ACPI
# table, and run guest.sh inside it. Needs an N2 VM with nested
# virtualization (knest1); see chapter 2.
set -e
cd "$(dirname "$0")"
./build.sh
KVER=${KVER:-7.0.0-44-generic}
exec vng -r "/boot/vmlinuz-$KVER" --cpus 2 --memory 1G \
  --qemu-opts="-acpitable file=acpi/ssdt.aml" -e ./guest.sh
