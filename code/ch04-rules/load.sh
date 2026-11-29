#!/bin/sh
# load.sh MODULE.ko [param=value ...]: insmod, show what insmod said and
# what the kernel logged, then rmmod if it loaded.
ko=$1; shift
m=$(basename "$ko" .ko)
mark="ch04-mark-$(date +%s%N)"
echo "\$ sudo insmod $m.ko $*"
echo "$mark" | sudo tee /dev/kmsg >/dev/null
if sudo insmod "$ko" "$@"; then
  sudo rmmod "$m"
else
  echo "(insmod exit status $?)"
fi
sudo dmesg | sed -n "/$mark/,\$p" | tail -n +2
