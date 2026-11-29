#!/bin/sh
# Run the kernel's own checks on one of the book's modules, rlog9 from
# chapter 9, built out of tree against Ubuntu's 7.0.0-44 headers: rustfmt
# with the kernel's settings, clippy (CLIPPY=1), the extra warnings of W=1,
# checkpatch.pl, and rustdoc. A copy is built, so chapter 9's folder stays
# as it is.
set -e
SRC=$HOME/code/ch09-lifetimes/rlog
W=$HOME/ch17-tools/rlog9
K=$HOME/src/ch17-linux           # v7.0, sparse (fetch-src.sh)
R=/usr/lib/rust-1.91/bin
KDIR=/lib/modules/$(uname -r)/build
TOOLS="RUSTC=$R/rustc RUSTFMT=$R/rustfmt CLIPPY_DRIVER=$R/clippy-driver
  RUSTDOC=$R/rustdoc BINDGEN=bindgen-0.65"
rm -rf "$W" && mkdir -p "$W"
cp "$SRC"/Kbuild "$SRC"/Makefile "$SRC"/*.rs "$W"/
git -C "$K" show v7.0:.rustfmt.toml > "$W/../kernel-rustfmt.toml"
git -C "$K" show v7.0:.clippy.toml > "$W/../kernel-clippy.toml"
cd "$W"

echo "== rustfmt with the kernel's .rustfmt.toml"
cat ../kernel-rustfmt.toml | grep -v '^#' | grep .
if $R/rustfmt --check --edition 2021 --config-path ../kernel-rustfmt.toml \
  rlog9.rs > ../rustfmt-kernel.txt 2>&1; then echo "clean"; else
  grep -c '^Diff in' ../rustfmt-kernel.txt | sed 's/$/ hunks differ/'
  head -24 ../rustfmt-kernel.txt; fi

echo "== rustfmt with the book's settings (max_width = 80)"
if $R/rustfmt --check --edition 2021 \
  --config-path "$HOME/code/ch09-lifetimes/rustfmt.toml" rlog9.rs; then
  echo "clean"; fi

echo "== plain build"
make -s -C "$KDIR" M="$W" $TOOLS modules 2>&1 | grep -v '^make'
ls -l rlog9.ko | awk '{print $5, $NF}'

echo "== CLIPPY=1"
rm -f rlog9.o
make -s -C "$KDIR" M="$W" $TOOLS CLIPPY=1 modules > ../clippy.txt 2>&1 || true
grep -E '^(warning|error)' ../clippy.txt | sort | uniq -c | sort -rn
grep -c '^warning' ../clippy.txt | sed 's/$/ warnings/' || true

echo "== W=1"
rm -f rlog9.o
make -s -C "$KDIR" M="$W" $TOOLS W=1 modules > ../w1.txt 2>&1 || true
grep -E '^(warning|error)' ../w1.txt | sort | uniq -c | sort -rn
grep -c '^warning' ../w1.txt | sed 's/$/ warnings/' || true

echo "== checkpatch.pl -f (v7.0) on rlog9.rs"
"$K/scripts/checkpatch.pl" --no-tree --strict -f rlog9.rs | tail -6 || true

echo "== make rustdoc for the external module"
make -C "$KDIR" M="$W" $TOOLS rustdoc 2>&1 | grep -v 'Entering\|Leaving' |
  tail -4 || true
