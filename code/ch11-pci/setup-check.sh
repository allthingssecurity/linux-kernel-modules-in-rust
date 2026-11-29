#!/bin/sh
# Check the QEMU lab for chapter 11 on the host (knest1), then inside a
# guest booted with vng-edu.sh: the kernel, its modules, the edu device.
cd "$(dirname "$0")"
t() { echo "\$ $1"; sh -c "$1"; }
if [ "$1" != guest ]; then
  t 'uname -r'
  t 'vng --version'
  t 'qemu-system-x86_64 --version | head -1'
  t 'qemu-system-x86_64 -device help | grep "\"edu\""'
  t 'ls -l /boot/vmlinuz-7.0.0-44-generic'
  t 'grep -c vmx /proc/cpuinfo; ls -l /dev/kvm'
  exec ./vng-edu.sh ./setup-check.sh guest
fi
t 'uname -r'
t 'grep "^CONFIG_RUST=" /lib/modules/$(uname -r)/build/.config'
t 'modprobe -n -v ax88796b'
t 'lspci -nn -d 1234:'
