#!/bin/sh
# Compile-check the debugfs patch: an x86_64 defconfig of master with Rust,
# the kernel crate and every in-tree user of kernel::debugfs (the two
# samples and nova-core), built with clippy. Run once on master as it is
# (./build-check.sh base) and once with the patch (./build-check.sh patch).
# No vmlinux, no boot: that is far too heavy for an e2-standard-2, and
# kmod1 cannot run QEMU guests. Needs flex, bison, libelf-dev, libssl-dev.
set -e
WHAT=${1:?base or patch}
WT=$HOME/src/ch17-master
B=$HOME/build/ch17-master
R=/usr/lib/rust-1.91/bin
BASE=$(cat "$HOME/src/ch17-master.txt")
for p in flex bison libelf-dev libssl-dev; do
  dpkg -s $p >/dev/null 2>&1 || sudo apt-get install -y -q $p >/dev/null
done
if [ "$WHAT" = base ]; then git -C "$WT" checkout -q --detach "$BASE"
else git -C "$WT" checkout -q ch17-debugfs-owner; fi
MK="make -C $WT O=$B CC=gcc HOSTCC=gcc RUSTC=$R/rustc HOSTRUSTC=$R/rustc
  RUSTDOC=$R/rustdoc RUSTFMT=$R/rustfmt CLIPPY_DRIVER=$R/clippy-driver
  BINDGEN=bindgen-0.71"
echo "== tree ($WHAT)"
git -C "$WT" log -1 --format='%h %s'
if [ ! -f "$B/.config" ]; then
  mkdir -p "$B"
  $MK -s defconfig
  "$WT/scripts/config" --file "$B/.config" -e RUST -e DEBUG_FS -e SAMPLES \
    -e SAMPLES_RUST -m SAMPLE_RUST_DEBUGFS -m SAMPLE_RUST_DEBUGFS_SCOPED \
    -m NOVA_CORE
  $MK -s olddefconfig
fi
echo "== config"
grep -E '^CONFIG_(RUST|DEBUG_FS|SAMPLE_RUST_DEBUGFS[A-Z_]*|NOVA_CORE|CC_IS_GCC|RUSTC_VERSION_TEXT|BINDGEN_VERSION_TEXT)=' "$B/.config"
$MK -s -j2 prepare
LOG=$HOME/ch17-build-$WHAT.full.log
t0=$(date +%s)
$MK -j2 CLIPPY=1 rust/ samples/rust/ drivers/gpu/nova-core/nova_core.o \
  > "$LOG" 2>&1 || echo "make failed"
t1=$(date +%s)
echo "== what was compiled (from $LOG)"
grep -E '^  (CLIPPY|RUSTC)' "$LOG" | grep -E 'kernel\.o|debugfs|nova_core' || true
echo "== warnings and errors"
grep -E '^(warning|error)' "$LOG" | sort | uniq -c || true
grep -c -E '^(warning|error)' "$LOG" | sed 's/$/ diagnostics/' || true
# A file_operations table in a module's own memory shows up as relocations
# from its .rodata (or .data.rel.ro) to the C functions the table names.
for o in samples/rust/rust_debugfs.o drivers/gpu/nova-core/nova_core.o; do
  echo "== $o: table entries pointing at seq_read, simple_open, single_release"
  readelf -rW "$B/$o" | awk '/^Relocation section/ {sec=$3}
    / (seq_read|simple_open|single_release)[ +]/ {n[sec]++}
    END {for (s in n) print "  " n[s], "in", s; if (!length(n)) print "  none"}'
  echo "== $o: debugfs tables it imports"
  nm "$B/$o" | grep -E ' U .*debugfs8file_ops' |
    sed -E 's/_R[A-Za-z0-9_]*6kernel7debugfs8file_ops[0-9]+/kernel::debugfs::/' |
    sort -u || true
done
echo "seconds: $((t1 - t0))"
