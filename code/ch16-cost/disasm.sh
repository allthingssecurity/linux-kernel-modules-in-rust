#!/bin/sh
# Chapter 16: what the machine code of rlog6 and rlog6_c does differently.
# First instruction of every function (is there a call to __fentry__?), the
# calls each write path makes in order, the panic paths the Rust module
# carries, and the bodies of the kernel-image functions Rust calls instead
# of inline C (read from /proc/kcore, so this needs sudo). Run build.sh
# first.
set -e
cd "$(dirname "$0")"
R=../ch06-locks/rlog/rlog6.ko
C=rlog6_c/rlog6_c.ko
dis() { objdump -dr --no-show-raw-insn -C "$1"; }
echo "== first instruction of each function"
for k in $R $C; do
  echo "-- $k"
  dis $k | awk '/^[0-9a-f]+ <.*>:$/ { name = $0; getline; getline x
      sub(/^ +[0-9a-f]+:\t/, "", $0); printf "%-36s %s\n", $0, name }' |
    grep -v "__pfx_" | sed 's/^\(.\{120\}\).*/\1/'
done
calls() {  # $1 module, $2 function label regex
  dis "$1" | awk -v f="$2" '$0 ~ f ":$" { on = 1; next }
    on && /^$/ { exit } on && /R_X86_64_PLT32/ {
    sub(/^.*R_X86_64_PLT32\t/, ""); sub(/-0x4$/, ""); print "   " $0 }'
}
echo "== calls in rlog6 write_iter, in order"
calls $R "<<rlog6::RlogFile as kernel::miscdevice::MiscDevice>::write_iter>"
echo "== calls in rlog6_c rlog_write_iter, in order"
calls $C "<rlog_write_iter>"
echo "== calls in rlog6 read_iter, in order"
calls $R "<<rlog6::RlogFile as kernel::miscdevice::MiscDevice>::read_iter>"
echo "== calls in rlog6_c rlog_read_iter, in order"
calls $C "<rlog_read_iter>"
echo "== zeroing and copying in each write path (size argument in %edx)"
for f in "$R|<<rlog6::RlogFile as kernel::miscdevice::MiscDevice>::write_iter>" \
  "$C|<rlog_write_iter>"; do
  k=${f%%|*}; l=${f#*|}
  echo "-- $l"
  dis $k | awk -v f="$l" '$0 ~ f ":$" { on = 1; next } on && /^$/ { exit }
    on && /mov +\$0x[0-9a-f]+,%edx|rep stos|rep movs|memset|memcpy|div /'
done
echo "== panic paths in rlog6 (calls, all functions)"
dis $R | grep -o "R_X86_64_PLT32.core::panicking::[a-z_:]*" | sort | uniq -c
echo "== stack frame of each write path"
dis $R | awk '/<<rlog6::RlogFile as .*write_iter>:$/ { on = 1 }
  on && /sub +\$0x[0-9a-f]+,%rsp/ {
  print "rlog6 write_iter:", $NF; on = 0 }'
dis $C | awk '/<rlog_write_iter>:$/ { on = 1 } on && /sub +\$0x[0-9a-f]+,%rsp/ {
  print "rlog6_c rlog_write_iter:", $NF; on = 0 }'
echo "== kernel-image functions behind the Rust calls (/proc/kcore)"
for s in rust_helper_get_current rust_helper_task_tgid_nr_ns \
  rust_helper_mutex_assert_is_held \
  _RNvXs_NtCsgPTuNF2M8XD_6kernel4timeNtB4_8RealTimeNtB4_11ClockSource9ktime_get \
  rust_helper_ktime_get_real rust_helper_mutex_lock rust_helper_spin_lock \
  rust_helper_spin_unlock rust_helper_refcount_inc; do
  a=$(sudo grep -E " $s\$" /proc/kallsyms | awk '{ print $1 }')
  [ -n "$a" ] || { echo "-- $s: not in kallsyms"; continue; }
  echo "-- $s at $a"
  # The address is too big for sh's arithmetic; bc does it in hex.
  e=$(echo "obase=16; ibase=16; $(echo $a | tr a-f A-F) + 40" | bc)
  sudo objdump -d --no-show-raw-insn /proc/kcore --start-address=0x$a \
    --stop-address=0x$e | awk '/^ *[0-9a-f]+:/' |
    awk '{ print } /\tret|jmp +0x/ { exit }' > /tmp/ch16-fn.txt
  # Name the targets of calls and jumps.
  while IFS= read -r l; do
    t=$(echo "$l" | grep -o -E "(call|jmp) +0x[0-9a-f]+" |
      grep -o "[0-9a-f]*$" || true)
    n=""
    [ -z "$t" ] || n=$(sudo grep "^${t#0x} " /proc/kallsyms | awk '{print $3}')
    echo "$l${n:+   <$n>}" | sed 's/^ *ffffffff//'
  done < /tmp/ch16-fn.txt
done
echo "== functions ftrace can trace (available_filter_functions), loaded"
for k in $R $C; do
  m=$(basename $k .ko)
  sudo insmod $k
  n=$(sudo grep -c "\[$m\]" /sys/kernel/tracing/available_filter_functions ||
    true)
  echo "$m: $n functions; __mcount_loc entries in the .ko:" \
    "$(($(size -A $k | awk '$1 == "__mcount_loc" { print $2 }' | grep . ||
    echo 0) / 8))"
  sudo rmmod $m
done
echo "== the calls inside the helper benchmark's spin loop"
calls cross/ch16_cross.ko "<<ch16_cross::Cross as kernel::Module>::init>" |
  uniq -c
calls cross_c/ch16_cross_c.ko "<init_module>" | uniq -c
