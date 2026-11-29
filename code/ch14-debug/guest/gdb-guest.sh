#!/bin/sh
# Inside the test kernel, for gdb.sh: load uafc_arc, wait while gdb
# attaches and loads its symbols, then read the device once.
insmod uaf-c/uafc_arc.ko
sleep 30
cat /dev/uafc_arc
