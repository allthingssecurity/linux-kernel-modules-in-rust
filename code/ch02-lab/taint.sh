#!/bin/sh
# Decode /proc/sys/kernel/tainted into the letters the kernel prints in an
# oops ("Tainted: G OE"). Bit meanings: Documentation/admin-guide/
# tainted-kernels.rst.
T=$(cat /proc/sys/kernel/tainted)
echo "tainted = $T"
i=0
for d in "P proprietary module" "F module force-loaded" "S out of spec" \
  "R module force-unloaded" "M machine check" "B bad page" "U user request" \
  "D kernel died (oops)" "A ACPI table overridden" "W warning" \
  "C staging driver" "I firmware workaround" "O out-of-tree module" \
  "E unsigned module" "L soft lockup" "K live patched" "X auxiliary" \
  "T struct randomization" "N test" "J fwctl"; do
  if [ $(( (T >> i) & 1 )) -eq 1 ]; then
    echo "  bit $i ($(( 1 << i ))): ${d%% *} = ${d#* }"
  fi
  i=$((i + 1))
done
