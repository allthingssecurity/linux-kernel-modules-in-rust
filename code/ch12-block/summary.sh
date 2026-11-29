#!/bin/sh
# Reduce bench.sh output to one line per configuration: IOPS median and
# min-max over the passes, latency p50 and p99 (medians over the passes),
# and the worst cyclictest pause seen in any pass.
# Usage: ./summary.sh bench.txt
python3 -I - "$1" <<'PY'
import statistics as st, sys
rows = {}
for line in open(sys.argv[1]):
    if line.startswith("#") or not line.strip():
        continue
    t, e, rw, qd, _, iops, p50, p99, ct = line.split()
    rows.setdefault((t, e, rw, int(qd)), []).append(
        (float(iops), float(p50), float(p99), int(ct)))
print("%-14s %-8s %-9s %2s %7s %15s %7s %8s %6s" % ("target", "engine",
      "rw", "qd", "kIOPS", "min-max", "p50 us", "p99 us", "ct us"))
for (t, e, rw, qd), r in rows.items():
    i = [x[0] / 1000 for x in r]
    print("%-14s %-8s %-9s %2d %7.1f %7.1f-%-7.1f %7.2f %8.1f %6d" % (
        t, e, rw, qd, st.median(i), min(i), max(i),
        st.median(x[1] for x in r), st.median(x[2] for x in r),
        max(x[3] for x in r)))
PY
