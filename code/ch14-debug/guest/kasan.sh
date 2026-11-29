#!/bin/sh
# Inside the test kernel: load one uafc module, run the close-versus-read
# trigger against it, and print what the kernel logged.
# Usage: guest/kasan.sh path/to/module.ko /dev/name
insmod "$1" || exit 1
dmesg -C
echo "== trigger: read after the other file was closed"
./uaf-c/trigger.sh "$2"
echo
echo "== dmesg"
dmesg
