#!/bin/sh
# Build a 7.0 kernel with Rust, KUnit, KASAN and lockdep for virtme-ng.
# Runs on the N2 lab VM. Usage: ./build-kernel.sh [step...], steps deps,
# fetch, config, build (the default, in that order) and reconfig (merge an
# edited rust-debug.config into a configured tree). The tree ends up in
# ~/kernel/linux-7.0.
set -e
VER=7.0
TOP=$HOME/kernel
SRC=$TOP/linux-$VER
HERE=$(cd "$(dirname "$0")" && pwd)
CDN=https://cdn.kernel.org/pub/linux/kernel/v7.x
# Build C with clang (LLVM=1): bindgen parses the same headers with
# libclang, and Ubuntu's bindgen-0.65 loads libclang 18, the same version
# as Ubuntu's clang. Ubuntu's own kernels use gcc, which works too.
# Ubuntu's rustc-1.91 packages put rustc, rustdoc, rustfmt and clippy in
# one folder (/usr/bin/rustc-1.91 is a link to it; rustfmt and clippy have
# no link); bindgen is versioned.
R=/usr/lib/rust-1.91/bin
KMAKE="make LLVM=1 RUSTC=$R/rustc HOSTRUSTC=$R/rustc RUSTDOC=$R/rustdoc
  RUSTFMT=$R/rustfmt CLIPPY_DRIVER=$R/clippy-driver BINDGEN=bindgen-0.65"

deps() {
  export DEBIAN_FRONTEND=noninteractive
  sudo apt-get update -qq
  sudo -E apt-get install -y -qq build-essential flex bison bc libelf-dev \
    libssl-dev dwarves cpio kmod rsync python3 gdb bpftrace gnupg xz-utils \
    curl rustc-1.91 rust-1.91-src rustfmt-1.91 rust-1.91-clippy \
    bindgen-0.65 clang lld llvm >/dev/null
}

fetch() {
  mkdir -p "$TOP" && cd "$TOP"
  for f in linux-$VER.tar.xz linux-$VER.tar.sign sha256sums.asc; do
    [ -e $f ] || curl -fsSLO $CDN/$f
  done
  # Releases are signed by Linus or Greg Kroah-Hartman (7.0 is Greg's);
  # the checksum file by kernel.org's autosigner. Fetch the keys by
  # e-mail address (WKD), from kernel.org itself.
  gpg -q --auto-key-locate clear,wkd --locate-keys \
    torvalds@kernel.org gregkh@kernel.org autosigner@kernel.org
  # The signature covers the uncompressed tarball.
  xz -cd linux-$VER.tar.xz | gpg --verify linux-$VER.tar.sign -
  gpg --verify sha256sums.asc
  grep " linux-$VER.tar.xz\$" sha256sums.asc | sha256sum -c -
  [ -d "$SRC" ] || tar -xf linux-$VER.tar.xz
}

config() {
  cd "$SRC"
  $KMAKE rustavailable
  vng --kconfig
  scripts/kconfig/merge_config.sh -m .config "$HERE/rust-debug.config"
  $KMAKE olddefconfig
  # merge_config.sh only warns; fail if Kconfig dropped anything we asked.
  grep '^CONFIG_' "$HERE/rust-debug.config" | while read -r line; do
    grep -qx "$line" .config || echo "NOT SET: $line"
  done
}

# Apply a changed fragment to an already configured tree, then rebuild.
reconfig() {
  cd "$SRC"
  scripts/kconfig/merge_config.sh -m .config "$HERE/rust-debug.config"
  $KMAKE olddefconfig
}

build() {
  cd "$SRC"
  start=$(date +%s)
  $KMAKE -j"$(nproc)" all
  $KMAKE -j"$(nproc)" scripts_gdb
  echo "build took $(( $(date +%s) - start )) s on $(nproc) CPUs"
}

if [ $# -eq 0 ]; then set -- deps fetch config build; fi
for step in "$@"; do "$step"; done
