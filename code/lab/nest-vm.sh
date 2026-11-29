#!/bin/sh
# Create a VM that can run QEMU with KVM inside it, for the chapters that boot
# test kernels (9 to 11, 14, 15). E2 machines have no nested virtualization, so this
# is an N2 (not free: about 10 cents an hour; delete it when you are done).
# It also installs Ubuntu's Rust-enabled kernel for virtme-ng to boot.
# Usage: ./nest-vm.sh NAME [MACHINE]
set -e
. "$(dirname "$0")/env.sh"
NAME=${1:?usage: nest-vm.sh NAME [MACHINE]}
gcloud compute instances create "$NAME" --project="$PROJECT" --zone="$ZONE" \
  --machine-type="${2:-n2-standard-2}" --enable-nested-virtualization \
  --image-family="$IMAGE_FAMILY" --image-project="$IMAGE_PROJECT" \
  --boot-disk-size=50GB --boot-disk-type=pd-balanced
cd "$(dirname "$0")"
./wait.sh "$NAME" && ./on.sh "$NAME" 'sudo apt-get update -qq &&
  sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq qemu-system-x86 \
  virtme-ng acpica-tools fio rt-tests >/dev/null &&
  sudo usermod -aG kvm $USER' &&
  ./copy-to.sh "$NAME" inside-rust-kernel.sh &&
  ./on.sh "$NAME" 'NOGRUB=1 sh inside-rust-kernel.sh &&
  echo "vmx flags: $(grep -c vmx /proc/cpuinfo)"; ls -l /dev/kvm; vng --version'
