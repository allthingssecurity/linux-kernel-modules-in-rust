#!/bin/sh
# Chapter 16: medians of bench.sh's runs. Usage: ./summary.sh bench-output
# For each target: write rate from rlogbench (median, min-max), and from
# rlogop the median over runs of each call's rate, mean, p50 and p99, plus
# the worst cyclictest pause before any of its runs.
f=${1:?usage: summary.sh FILE}
med() { sort -n | awk '{ a[NR] = $1 } END { m = (NR % 2) ? a[(NR + 1) / 2] :
  (a[NR / 2] + a[NR / 2 + 1]) / 2; printf "%.0f %.0f-%.0f", m, a[1], a[NR] }'; }
field() {  # $1 target, $2 kind, $3 field name
  grep "^$1 run [0-9]* $2 " "$f" | awk -v k="$3" '{ for (i = 1; i < NF; i++)
    if ($i == k) print $(i + 1) }'
}
printf "%-17s %-24s %-22s %-22s %s\n" target "rlogbench writes/s" \
  "rlogop write/s (ns)" "rlogop read/s (ns)" "p50/p99 w, r ns; ct us"
for t in null rlog6 rlog6_c ch16_rlog6_noovf; do
  w=$(field $t write per_sec | med)
  ow=$(field $t pair write_per_sec | med | cut -d" " -f1)
  owm=$(field $t pair write_mean_ns | med | cut -d" " -f1)
  orr=$(field $t pair read_per_sec | med | cut -d" " -f1)
  orm=$(field $t pair read_mean_ns | med | cut -d" " -f1)
  p=$(for k in write_p50_ns write_p99_ns read_p50_ns read_p99_ns; do
    field $t pair $k | med | cut -d" " -f1; done | tr '\n' '/')
  ct=$(field $t "[a-z]*" cyclictest_max_us | sort -n | tail -1)
  printf "%-17s %-24s %-22s %-22s %s %s\n" $t "$w" "$ow ($owm)" \
    "$orr ($orm)" "${p%/}" "$ct"
done
