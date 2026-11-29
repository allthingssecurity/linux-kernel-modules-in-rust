#!/bin/sh
# Boot Ubuntu's generic 7.0.0-44 kernel (the one kmod1 runs) in QEMU with
# virtme-ng and run one command in it as root. An oops in the guest costs
# nothing; the host and its -gcp kernel are not touched.
# Usage: ./vng.sh COMMAND [ARGS...]
KVER=${KVER:-7.0.0-44-generic}
HERE=$(cd "$(dirname "$0")" && pwd)
# VERBOSE=1 also shows the guest's kernel console, which is where an oops
# goes when it stops the guest before our script can print the log.
exec timeout 90 vng -r "/boot/vmlinuz-$KVER" --cpus 2 --memory 1G \
  ${VERBOSE:+--verbose} --user root --cwd "$HERE" -e "$*"
