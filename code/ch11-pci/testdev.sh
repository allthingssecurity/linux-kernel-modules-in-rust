#!/bin/sh
# Runs inside a guest booted with EXTRA="-device pci-testdev": our class
# match also offers QEMU's pci-testdev (1b36:0005) to ch11_edu1.
cd "$(dirname "$0")"
t() { echo "\$ $1"; sh -c "$1"; }
sudo dmesg -C
t 'lspci -nn -d ::00ff'
t 'sudo insmod edu1/ch11_edu1.ko'
t 'sudo dmesg -c -t'
t 'lspci -k -d 1b36:0005'
t 'lspci -k -d 1234:11e8'
t 'sudo rmmod ch11_edu1'
