#!/bin/sh
# Runs inside the guest: load, bind, unbind and unload chapter 10's
# modules, printing each command and the kernel log lines it caused.
cd "$(dirname "$0")"
t() { echo "\$ $1"; sh -c "$1"; }
log() { sudo dmesg -c -t; }
sudo dmesg -C
echo "== kernel $(uname -r)"
t 'ls /sys/bus/platform/devices | grep -i lnux'
t 'cat /sys/bus/platform/devices/LNUXC010:00/modalias'
t 'modinfo -F alias plat/ch10_plat.ko aux/ch10_aux.ko'
echo "== 1. the driver arrives; the ACPI device is already there"
t 'sudo insmod plat/ch10_plat.ko'; log
t 'ls /sys/bus/platform/drivers/ch10_plat'
t 'ls /sys/bus/auxiliary/devices'
echo "== 2. two more devices arrive; the driver is already there"
t 'sudo insmod pdev/ch10_pdev.ko'; log
t 'ls /sys/bus/platform/drivers/ch10_plat'
echo "== 3. a driver for the auxiliary devices"
t 'sudo insmod aux/ch10_aux.ko'; log
t 'ls /sys/bus/auxiliary/drivers'
t 'ls /sys/bus/auxiliary/drivers/*'
t 'readlink -f /sys/bus/auxiliary/devices/ch10_plat.part.1'
t 'readlink -f /sys/bus/auxiliary/devices/ch10_plat.part.0'
echo "== 4. unbind and bind one device by hand"
t 'echo ch10_plat.1 | sudo tee /sys/bus/platform/drivers/ch10_plat/unbind'
log
t 'ls /sys/bus/platform/devices/ch10_plat.1'
t 'echo ch10_plat.1 | sudo tee /sys/bus/platform/drivers/ch10_plat/bind'
log
echo "== 5. unload: devices first, then the drivers"
t 'sudo rmmod ch10_pdev'; log
t 'sudo rmmod ch10_plat'; log
t 'sudo rmmod ch10_aux'; log
t 'ls /sys/bus/platform/devices/LNUXC010:00/'
