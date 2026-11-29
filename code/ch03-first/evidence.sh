#!/bin/sh
# The evidence behind two surprises in chapter 3: a Rust parameter that is
# not in sysfs, and modprobe listing only some of the module's imports.
cd "$(dirname "$0")"
H=/usr/src/linux-hwe-7.0-headers-7.0.0-44
SRC=$HOME/src/linux-7.0
sh build.sh >/dev/null
echo "== 1. the parameter"
sudo insmod hello/ch03_hello.ko repeat=2
echo "\$ ls /sys/module/ch03_hello/"
ls /sys/module/ch03_hello/
echo "\$ ls /sys/module/ch03_hello/parameters"
ls /sys/module/ch03_hello/parameters 2>&1 || true
sudo rmmod ch03_hello
echo "\$ grep -n -B4 -A1 \"perm: 0\" rust/macros/module.rs   (v7.0)"
grep -n -B4 -A1 "perm: 0" $SRC/rust/macros/module.rs
echo "== 2. the imports"
echo "\$ grep MODVERSIONS /boot/config-\$(uname -r)"
grep MODVERSIONS /boot/config-$(uname -r)
echo "\$ grep -n -A3 \"struct modversion_info {\" include/linux/module.h"
grep -n -A3 "struct modversion_info {" $H/include/linux/module.h
grep -rn "define __MODULE_NAME_LEN" $H/include/ | head -1
K=hello/ch03_hello.ko
echo "\$ readelf -W -S $K | grep vers"
readelf -W -S $K | grep vers
echo "\$ readelf -p __version_ext_names $K"
readelf -p __version_ext_names $K
echo "\$ readelf -p __versions $K   (names in the 64-byte entries)"
readelf -p __versions $K
echo "\$ grep -n -A9 \"if (strlen(s->name) >= MODULE_NAME_LEN)\" modpost.c"
grep -n -B1 -A9 "if (strlen(s->name) >= MODULE_NAME_LEN)" \
  $SRC/scripts/mod/modpost.c
