#!/bin/sh
# Chapter 16: what the Rust toolchain adds to a machine. Installed size of
# each package (dpkg's Installed-Size, KiB), the download size, and the
# directories they fill.
cd "$(dirname "$0")"
K=$(uname -r)
for p in rustc-1.91 libstd-rust-1.91 libstd-rust-1.91-dev rust-1.91-src \
  rustfmt-1.91 rust-1.91-clippy cargo-1.91 bindgen-0.65 "linux-lib-rust-$K" \
  clang-17 libclang1-17t64 libclang-cpp17t64 libllvm17t64 rustc \
  "linux-headers-$K" linux-hwe-7.0-headers-7.0.0-44 \
  gcc-13 gcc-13-x86-64-linux-gnu cpp-13-x86-64-linux-gnu libgcc-13-dev; do
  s=$(dpkg-query -W -f '${Installed-Size}' "$p" 2>/dev/null) ||
    { echo "$p: not installed"; continue; }
  d=$(apt-cache show "$p" 2>/dev/null | awk '/^Size:/ { print $2; exit }')
  printf "%-40s installed %8s KiB  download %10s bytes\n" "$p" "$s" "$d"
done
echo "== bindgen-0.65's dependencies"
apt-cache depends bindgen-0.65 | awk '/Depends:/ { print $2 }' | tr '\n' ' '
echo
echo "== rustc-1.91's dependencies"
apt-cache depends rustc-1.91 libstd-rust-1.91 2>/dev/null |
  awk '/Depends:/ { print $2 }' | sort -u | tr '\n' ' '; echo
for p in $(apt-cache depends rustc-1.91 libstd-rust-1.91 2>/dev/null |
  awk '/Depends:/ { print $2 }' | sort -u | grep -i -E "llvm|rust"); do
  printf "%-40s installed %8s KiB\n" "$p" \
    "$(dpkg-query -W -f '${Installed-Size}' $p 2>/dev/null)"
done
echo "== directories"
sudo du -sh /usr/lib/rust-1.91 /usr/src/linux-lib-rust-$K \
  /usr/src/rustc-1.91* /usr/lib/x86_64-linux-gnu/libLLVM* \
  /usr/src/linux-headers-$K /usr/lib/gcc/x86_64-linux-gnu/13 2>/dev/null
