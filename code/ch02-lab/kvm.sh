#!/bin/sh
# Can this VM run QEMU with KVM? It needs the vmx CPU flag and /dev/kvm.
M=http://metadata.google.internal/computeMetadata/v1/instance/machine-type
echo "machine: $(curl -s -H Metadata-Flavor:Google $M | sed "s|.*/||")"
echo "vmx flags: $(grep -c vmx /proc/cpuinfo)"
ls -l /dev/kvm 2>&1 || true
