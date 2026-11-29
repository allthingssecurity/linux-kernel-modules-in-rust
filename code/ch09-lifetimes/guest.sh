#!/bin/sh
# Runs inside the vng guest as root: one unload test, then the kernel log.
# The test runs in a child shell, so an oops that kills it still lets us
# print what the kernel said. Usage: ./guest.sh CASE
cd "$(dirname "$0")"
R8=../ch08-controls/rlog/rlog8.ko
R9=rlog/rlog9.ko
H=tools/target/release/hold
rm -f /tmp/go
log() { dmesg | sed "s/^\[[ 0-9.]*\] //" | grep -v -e "^rlog[89]: loaded"; }
dmesg -C
echo "== $1 ($(uname -r))"
case $1 in
open-read|open-close) sh -c "
  insmod $R8 period=0; echo first > /dev/rlog; echo second > /dev/rlog
  $H /dev/rlog ${1#open-} & sleep 0.5
  lsmod | grep -E '^(Module|rlog8) '
  rmmod rlog8 && echo 'rmmod rlog8: succeeded'
  touch /tmp/go; sleep 2" ;;
sleeper) sh -c "
  insmod $R8 period=0
  cat /dev/rlog & sleep 1
  grep -l rlog8 /proc/\$!/stack >/dev/null && echo 'cat sleeps in rlog8'
  cat /proc/\$!/stack | head -2
  rmmod rlog8 3<&- && echo 'rmmod rlog8: succeeded'
  sleep 2; echo \"cat still asleep: \$(cat /proc/\$!/wchan)\"
  echo \"sending SIGTERM at \$(cut -d' ' -f1 /proc/uptime) s\"
  kill \$!; sleep 1; echo 'signal sent'" ;;
fixed) sh -c "
  insmod $R9 period=0; echo first > /dev/rlog
  exec 3</dev/rlog
  lsmod | grep -E '^(Module|rlog9) '
  rmmod rlog9 3<&-
  dd bs=512 count=1 status=none <&3
  exec 3<&-
  cat /dev/rlog & sleep 1
  rmmod rlog9
  kill \$!; wait \$! 2>/dev/null; sleep 0.5
  lsmod | grep -E '^rlog9 '
  rmmod rlog9 && echo 'rmmod rlog9: succeeded'" ;;
modget) sh -c "
  insmod rlog-modget/rlog9.ko period=0
  exec 3</dev/rlog
  lsmod | grep -E '^(Module|rlog9) '
  rmmod rlog9 3<&-
  exec 3<&-
  rmmod rlog9 && echo 'rmmod rlog9: succeeded'" ;;
debugfs) sh -c "
  insmod ${2:-$R8} period=0
  M=\$(basename ${2:-$R8} .ko)
  $H /sys/kernel/debug/\$M/stats & sleep 0.5
  lsmod | grep -E \"^(Module|\$M) \"
  rmmod \$M && echo \"rmmod \$M: succeeded\"
  touch /tmp/go; sleep 2" ;;
sysfs) sh -c "
  insmod $R8 period=0
  $H /sys/class/misc/rlog/limit & sleep 0.5
  rmmod rlog8 && echo 'rmmod rlog8: succeeded'
  touch /tmp/go; sleep 2" ;;
work) sh -c "
  insmod work/ch09_work.ko mode=$2 fix=$3
  sleep 0.5
  t0=\$(date +%s%N)
  rmmod ch09_work && ms=\$(( (\$(date +%s%N) - t0) / 1000000 )) &&
    echo \"rmmod ch09_work: succeeded after \$ms ms\"
  sleep 5; echo 'waited 5 s'" ;;
esac
echo "== kernel log"
log
