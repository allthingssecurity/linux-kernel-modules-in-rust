#!/bin/sh
# Build chapter 10's three modules and the ACPI table.
# On a kmod VM (running the generic kernel) KVER defaults to `uname -r`;
# knest1 runs the -gcp kernel, so there we build for the generic one.
set -e
cd "$(dirname "$0")"
case "$(uname -r)" in
  *-generic) KVER=${KVER:-$(uname -r)} ;;
  *) KVER=${KVER:-7.0.0-44-generic} ;;
esac
# Ubuntu's rustfmt-1.91 package puts no rustfmt-1.91 in /usr/bin. The
# kernel formats to 100 columns; the book checks 80, so listings fit.
RUSTFMT=${RUSTFMT:-/usr/lib/rust-1.91/bin/rustfmt}
for m in plat pdev aux; do
  make -s -C $m KVER="$KVER"
  "$RUSTFMT" --check --edition 2021 --config max_width=80 $m/*.rs
done
iasl -p acpi/ssdt acpi/ssdt.dsl >/dev/null
ls -l */*.ko acpi/ssdt.aml
