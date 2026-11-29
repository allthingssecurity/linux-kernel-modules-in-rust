#!/bin/sh
# How much Rust does the running kernel carry? Run on the lab VM:
#   sudo ./rustcheck.sh
# Rust symbols are v0-mangled and start with _R; C symbols never do.
K=$(uname -r)
echo "== kernel"
cat /proc/version_signature 2>/dev/null || echo "$K"
echo "== config"
grep -E '^CONFIG_RUST=|^CONFIG_RUSTC_VERSION_TEXT=' "/boot/config-$K"
grep -E 'CONFIG_(ANDROID_BINDER_IPC_RUST|NOVA_CORE|BLK_DEV_RUST_NULL)[ =]' \
  "/boot/config-$K"
grep -E 'CONFIG_(AX88796B_RUST_PHY|DRM_PANIC_SCREEN_QR_CODE)[ =]' \
  "/boot/config-$K"
echo "== Rust functions in the running kernel"
awk '$2 ~ /^[tT]$/ && $3 ~ /^_R/ { if ($4 == "") b++; else m++ }
  END { printf "built in: %d, in loaded modules: %d\n", b, m }' /proc/kallsyms
# Which crate: the v0 mangling spells crate names with their length.
awk '$2 ~ /^[tT]$/ && $3 ~ /^_R/ && $4 == "" {
    if ($3 ~ /6kernel/) k++; else if ($3 ~ /4core/) c++; else o++ }
  END { printf "kernel crate: %d, core only: %d, other: %d\n", k, c, o }' \
  /proc/kallsyms
echo "== modules shipped for $K that contain Rust code"
total=0 rust=0
for f in $(find "/lib/modules/$K" -name '*.ko*'); do
  total=$((total + 1))
  case $f in
    *.zst) cat_=zstdcat ;;
    *) cat_=cat ;;
  esac
  if $cat_ "$f" 2>/dev/null | grep -a -q '_RNv'; then
    rust=$((rust + 1))
    echo "  $f"
  fi
done
echo "$rust of $total modules"
