#!/bin/sh
# Map the addresses in rsoops's oops back to Rust source lines, three ways,
# and demangle its symbols. Run on the build VM after run.sh.
cd "$(dirname "$0")" || exit 1
K=$HOME/kernel/linux-7.0
F=$(nm rsoops.ko | awk '/ t _RN.*rec_len$/ {print $3}')
echo "\$ nm rsoops.ko | grep rec_len"; nm rsoops.ko | grep rec_len
echo; echo "\$ scripts/faddr2line rsoops.ko $F+0x1c/0xc0"
"$K/scripts/faddr2line" rsoops.ko "$F+0x1c/0xc0"
echo; echo "\$ addr2line -f -i -C -e rsoops.ko -j .text 0x2c"
addr2line -f -i -C -e rsoops.ko -j .text 0x2c
echo; echo "\$ gdb -batch -ex 'list *($F+0x1c)' -ex 'list *(init_module+0xa0)'"
gdb -q -batch -ex "list *($F+0x1c)" -ex "list *(init_module+0xa0)" \
  rsoops.ko 2>&1 | grep -v debug_names
echo; echo "\$ nm rsoops.ko | grep _RN | llvm-cxxfilt (and c++filt)"
nm rsoops.ko | awk '/ _RN/ {print $3}' | while read -r s; do
  printf '%s\n  llvm-cxxfilt: %s\n  c++filt:      %s\n' "$s" \
    "$(echo "$s" | llvm-cxxfilt)" "$(echo "$s" | c++filt)"
done
echo; echo "\$ the KASAN report's function in uafc_unsafe, demangled"
sed -n 's/.*slab-use-after-free in \([^+]*\)+.*/\1/p' \
  "$HOME/results/ch14-uaf-unsafe-kasan.txt" | while read -r s; do
  echo "$s"; echo "  llvm-cxxfilt: $(echo "$s" | llvm-cxxfilt)"
done
