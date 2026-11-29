#!/bin/sh
# Run both kprobe checks on Ubuntu's kernel (a kmod VM), under the VM lock.
cd "$(dirname "$0")" || exit 1
echo "# $(hostname), $(uname -r), $(date -u +%Y-%m-%d)"
echo "\$ ./ubuntu-bpftrace.sh"; ./ubuntu-bpftrace.sh 2>&1
echo; echo "\$ sudo tail -3 /sys/kernel/tracing/error_log"
sudo tail -3 /sys/kernel/tracing/error_log
echo; echo "\$ ./ubuntu-kprobe-debug.sh"; ./ubuntu-kprobe-debug.sh 2>&1
echo; echo "\$ sudo dmesg | grep trace_kprobe | tail -6"
sudo dmesg | grep trace_kprobe | tail -6
echo; echo "\$ grep KPROBE_EVENTS_ON_NOTRACE /boot/config-\$(uname -r)"
grep KPROBE_EVENTS_ON_NOTRACE /boot/config-$(uname -r)
lsmod | grep uafc_arc || echo "(uafc_arc unloaded)"
