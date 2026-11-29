#!/bin/sh
# Chapter 6: the attempts without a lock, then rlog6 with a Mutex and with a
# SpinLock: per-file counters in fdinfo, and a stress test with 4 writers and
# a drainer. Prints everything the chapter quotes (bench.sh measures speed).
set -e
cd "$(dirname "$0")"
./build.sh >/dev/null 2>&1
mark() { MARK=$(sudo dmesg | wc -l); }
newlog() { sudo dmesg | tail -n +$((MARK + 1)); }
quiet() { grep -v -e "compiler differs" -e "was built by" -e "You are using" \
  -e Entering -e Leaving -e "^make" -e "__sub-make" -e "Makefile.build"; }

for a in plain refcell static; do
  echo "== nolock attempt: $a"
  quiet < nolock/$a.log | sed -n '/^error/,/^error: aborting/p'
done

echo "== lock debugging in this kernel"
grep -E "LOCKDEP|PROVE_LOCKING|DEBUG_ATOMIC_SLEEP" /boot/config-$(uname -r)

for lock in mutex spin; do
  echo "== rlog6-$lock"
  mark
  sudo insmod rlog/rlog6-$lock.ko
  sudo chmod 0666 /dev/rlog
  newlog
  # Two writes and one read on one file, then that file's counters.
  sh -c 'exec 3<>/dev/rlog; echo one >&3; echo two >&3;
    dd bs=512 count=1 status=none <&3; cat /proc/$$/fdinfo/3'
  tools/target/release/rlogstress 4 50000
  echo "-- bad buffers: the record is gone after a faulting read"
  tools/target/release/efault
  mark
  sudo rmmod rlog6
  newlog
done
